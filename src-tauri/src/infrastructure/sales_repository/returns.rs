use crate::domain::error::ApplicationError;
use crate::domain::models::{CreateSaleReturnInput, SaleReturnRecord, SaleStatus};
use crate::infrastructure::database::DatabaseHandle;
use crate::infrastructure::inventory_repository::{
    record_stock_movement_in_connection, StockMovementEntry,
};
use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

pub fn create_sale_return(
    database_handle: &DatabaseHandle,
    input: &CreateSaleReturnInput,
) -> Result<SaleReturnRecord, ApplicationError> {
    let return_id = Uuid::new_v4().to_string();
    let timestamp = Utc::now().to_rfc3339();
    let normalized_notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);

    let total_refund = database_handle.with_transaction(|transaction| {
        let sale_row: Option<(String, Option<String>, i64, i64)> = transaction
            .query_row(
                "SELECT status, customer_id, total_amount, paid_amount FROM sales WHERE id = ?1",
                params![input.sale_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;

        let Some((status_raw, customer_id, total_amount, paid_amount)) = sale_row else {
            return Err(ApplicationError::NotFound(input.sale_id.clone()));
        };
        if status_raw == SaleStatus::Voided.as_str() {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.saleAlreadyVoided",
            });
        }

        let mut refund_amount: i64 = 0;
        let mut prepared_returns: Vec<(String, String, f64, i64, i64)> = Vec::new();

        for item in &input.items {
            let item_row: Option<(String, f64, i64)> = transaction
                .query_row(
                    "SELECT product_id, quantity, unit_selling_price
                     FROM sale_items
                     WHERE id = ?1 AND sale_id = ?2",
                    params![item.sale_item_id, input.sale_id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()?;

            let Some((product_id, sold_quantity, unit_selling_price)) = item_row else {
                return Err(ApplicationError::NotFound(item.sale_item_id.clone()));
            };

            let already_returned: f64 = transaction.query_row(
                "SELECT COALESCE(SUM(quantity), 0) FROM sale_return_items WHERE sale_item_id = ?1",
                params![item.sale_item_id],
                |row| row.get(0),
            )?;

            if item.quantity > (sold_quantity - already_returned) + 1e-6 {
                return Err(ApplicationError::InvalidInput {
                    translation_key: "errors.validationFailure",
                    details: None,
                });
            }

            let line_total = (item.quantity * (unit_selling_price as f64)).round() as i64;
            refund_amount = refund_amount.saturating_add(line_total);
            prepared_returns.push((
                item.sale_item_id.clone(),
                product_id,
                item.quantity,
                unit_selling_price,
                line_total,
            ));
        }

        transaction.execute(
            "INSERT INTO sale_returns (id, sale_id, total_refund_amount, notes, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![return_id, input.sale_id, refund_amount, normalized_notes, timestamp],
        )?;

        for (sale_item_id, product_id, quantity, unit_selling_price, line_total) in prepared_returns
        {
            let return_item_id = Uuid::new_v4().to_string();
            transaction.execute(
                "INSERT INTO sale_return_items (
                    id, sale_return_id, sale_item_id, product_id, quantity, unit_selling_price, line_total
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    return_item_id,
                    return_id,
                    sale_item_id,
                    product_id,
                    quantity,
                    unit_selling_price,
                    line_total
                ],
            )?;

            let current_stock: f64 = transaction.query_row(
                "SELECT stock_quantity FROM products WHERE id = ?1",
                params![product_id],
                |row| row.get(0),
            )?;
            let next_stock = current_stock + quantity;
            transaction.execute(
                "UPDATE products SET stock_quantity = ?1, updated_at = ?2 WHERE id = ?3",
                params![next_stock, timestamp, product_id],
            )?;
            record_stock_movement_in_connection(
                transaction,
                StockMovementEntry {
                    product_id: &product_id,
                    movement_kind: "sale_return",
                    quantity_delta: quantity,
                    quantity_after: next_stock,
                    reference_id: Some(&input.sale_id),
                    notes: normalized_notes.as_deref(),
                    timestamp: &timestamp,
                },
            )?;
        }

        let new_total = (total_amount - refund_amount).max(0);
        let new_paid = paid_amount.min(new_total);
        let previous_unpaid = (total_amount - paid_amount).max(0);
        let new_unpaid = (new_total - new_paid).max(0);
        let credit_reduction = (previous_unpaid - new_unpaid).max(0);

        transaction.execute(
            "UPDATE sales SET total_amount = ?1, paid_amount = ?2 WHERE id = ?3",
            params![new_total, new_paid, input.sale_id],
        )?;

        if credit_reduction > 0 {
            if let Some(customer) = customer_id.as_deref() {
                transaction.execute(
                    "UPDATE customers SET balance = balance - ?1, updated_at = ?2 WHERE id = ?3",
                    params![credit_reduction, timestamp, customer],
                )?;
                let ledger_id = Uuid::new_v4().to_string();
                transaction.execute(
                    "INSERT INTO customer_ledger_entries (id, customer_id, entry_kind, amount, reference_id, notes, created_at)
                     VALUES (?1, ?2, 'sale_void_reversal', ?3, ?4, ?5, ?6)",
                    params![
                        ledger_id,
                        customer,
                        credit_reduction,
                        input.sale_id,
                        normalized_notes,
                        timestamp
                    ],
                )?;
            }
        }

        Ok(refund_amount)
    })?;

    Ok(SaleReturnRecord {
        id: return_id,
        sale_id: input.sale_id.clone(),
        total_refund_amount: total_refund,
        notes: normalized_notes,
        created_at: timestamp,
    })
}
