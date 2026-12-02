use super::queries::get_sale_by_id;
use crate::domain::error::ApplicationError;
use crate::domain::models::{CreateSaleInput, SaleRecord, SaleStatus};
use crate::infrastructure::database::DatabaseHandle;
use crate::infrastructure::inventory_repository::{
    record_stock_movement_in_connection, StockMovementEntry,
};
use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

pub fn create_sale(
    database_handle: &DatabaseHandle,
    input: &CreateSaleInput,
) -> Result<SaleRecord, ApplicationError> {
    let sale_id = Uuid::new_v4().to_string();
    let timestamp = Utc::now().to_rfc3339();
    let normalized_customer_id = input
        .customer_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let normalized_notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);

    database_handle.with_transaction(|transaction| {
        let next_invoice_number: i64 = transaction.query_row(
            "SELECT COALESCE(MAX(invoice_number), 1000) + 1 FROM sales",
            [],
            |row| row.get(0),
        )?;

        let mut subtotal_amount: i64 = 0;
        let mut prepared_items: Vec<(String, String, f64, f64, i64, i64, i64)> = Vec::new();

        for item in &input.items {
            let row_data: Option<(String, i64, f64)> = transaction
                .query_row(
                    "SELECT name, purchase_price, stock_quantity FROM products WHERE id = ?1 AND is_archived = 0",
                    params![item.product_id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()?;

            let Some((product_name, unit_purchase_price, current_stock)) = row_data else {
                return Err(ApplicationError::NotFound(item.product_id.clone()));
            };

            if current_stock < item.quantity {
                return Err(ApplicationError::Conflict {
                    translation_key: "errors.insufficientStock",
                });
            }

            let line_total = (item.quantity * (item.unit_selling_price as f64)).round() as i64;
            subtotal_amount = subtotal_amount.saturating_add(line_total);
            prepared_items.push((
                item.product_id.clone(),
                product_name,
                item.quantity,
                current_stock - item.quantity,
                unit_purchase_price,
                item.unit_selling_price,
                line_total,
            ));
        }

        if input.discount_amount > subtotal_amount {
            return Err(ApplicationError::InvalidInput {
                translation_key: "validation.discountExceedsTotal",
                details: None,
            });
        }

        let total_amount = subtotal_amount - input.discount_amount;
        let effective_paid = input.paid_amount.min(total_amount);

        transaction.execute(
            "INSERT INTO sales (
                id, invoice_number, customer_id, subtotal_amount, discount_amount,
                total_amount, paid_amount, payment_method, status, notes, created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                sale_id,
                next_invoice_number,
                normalized_customer_id,
                subtotal_amount,
                input.discount_amount,
                total_amount,
                effective_paid,
                input.payment_method.as_str(),
                SaleStatus::Completed.as_str(),
                normalized_notes,
                timestamp
            ],
        )?;

        for (
            product_id,
            product_name,
            quantity,
            stock_after,
            purchase_price,
            selling_price,
            line_total,
        ) in prepared_items
        {
            let item_id = Uuid::new_v4().to_string();
            transaction.execute(
                "INSERT INTO sale_items (
                    id, sale_id, product_id, product_name_snapshot,
                    quantity, unit_purchase_price, unit_selling_price, line_total
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    item_id,
                    sale_id,
                    product_id,
                    product_name,
                    quantity,
                    purchase_price,
                    selling_price,
                    line_total
                ],
            )?;

            transaction.execute(
                "UPDATE products SET stock_quantity = stock_quantity - ?1, updated_at = ?2 WHERE id = ?3",
                params![quantity, timestamp, product_id],
            )?;
            record_stock_movement_in_connection(
                transaction,
                StockMovementEntry {
                    product_id: &product_id,
                    movement_kind: "sale_out",
                    quantity_delta: -quantity,
                    quantity_after: stock_after,
                    reference_id: Some(&sale_id),
                    notes: None,
                    timestamp: &timestamp,
                },
            )?;
        }

        let unpaid_balance = total_amount - effective_paid;
        if unpaid_balance > 0 {
            let Some(customer_id) = normalized_customer_id.as_deref() else {
                return Err(ApplicationError::InvalidInput {
                    translation_key: "validation.customerRequiredForCredit",
                    details: None,
                });
            };
            transaction.execute(
                "UPDATE customers SET balance = balance + ?1, updated_at = ?2 WHERE id = ?3",
                params![unpaid_balance, timestamp, customer_id],
            )?;
            let ledger_id = Uuid::new_v4().to_string();
            transaction.execute(
                "INSERT INTO customer_ledger_entries (id, customer_id, entry_kind, amount, reference_id, notes, created_at)
                 VALUES (?1, ?2, 'sale_credit', ?3, ?4, ?5, ?6)",
                params![
                    ledger_id,
                    customer_id,
                    unpaid_balance,
                    sale_id,
                    normalized_notes,
                    timestamp
                ],
            )?;
        }

        Ok(())
    })?;

    get_sale_by_id(database_handle, &sale_id)?
        .ok_or_else(|| ApplicationError::NotFound(sale_id))
}

pub fn void_sale(
    database_handle: &DatabaseHandle,
    sale_id: &str,
) -> Result<SaleRecord, ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    database_handle.with_transaction(|transaction| {
        let sale_row: Option<(String, Option<String>, i64, i64)> = transaction
            .query_row(
                "SELECT status, customer_id, total_amount, paid_amount FROM sales WHERE id = ?1",
                params![sale_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;

        let Some((status_raw, customer_id, total_amount, paid_amount)) = sale_row else {
            return Err(ApplicationError::NotFound(sale_id.to_string()));
        };
        if status_raw == SaleStatus::Voided.as_str() {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.saleAlreadyVoided",
            });
        }

        let mut statement = transaction.prepare(
            "SELECT product_id, quantity FROM sale_items WHERE sale_id = ?1",
        )?;
        let rows = statement.query_map(params![sale_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?))
        })?;
        let mut items_to_restore = Vec::new();
        for row_result in rows {
            items_to_restore.push(row_result?);
        }
        drop(statement);

        for (product_id, quantity) in items_to_restore {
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
                    movement_kind: "sale_void_restore",
                    quantity_delta: quantity,
                    quantity_after: next_stock,
                    reference_id: Some(sale_id),
                    notes: None,
                    timestamp: &timestamp,
                },
            )?;
        }

        let unpaid_balance = total_amount - paid_amount;
        if unpaid_balance > 0 {
            if let Some(customer) = customer_id.as_deref() {
                transaction.execute(
                    "UPDATE customers SET balance = balance - ?1, updated_at = ?2 WHERE id = ?3",
                    params![unpaid_balance, timestamp, customer],
                )?;
                let ledger_id = Uuid::new_v4().to_string();
                transaction.execute(
                    "INSERT INTO customer_ledger_entries (id, customer_id, entry_kind, amount, reference_id, notes, created_at)
                     VALUES (?1, ?2, 'sale_void_reversal', ?3, ?4, NULL, ?5)",
                    params![ledger_id, customer, unpaid_balance, sale_id, timestamp],
                )?;
            }
        }

        transaction.execute(
            "UPDATE sales SET status = ?1 WHERE id = ?2",
            params![SaleStatus::Voided.as_str(), sale_id],
        )?;

        Ok(())
    })?;

    get_sale_by_id(database_handle, sale_id)?
        .ok_or_else(|| ApplicationError::NotFound(sale_id.to_string()))
}
