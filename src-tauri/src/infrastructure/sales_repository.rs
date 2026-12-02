use crate::domain::error::ApplicationError;
use crate::domain::models::{
    CreateSaleInput, PaymentMethod, SaleItemRecord, SaleRecord, SaleStatus,
};
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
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
        let mut prepared_items: Vec<(String, String, f64, i64, i64, i64)> = Vec::new();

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

        for (product_id, product_name, quantity, purchase_price, selling_price, line_total) in
            prepared_items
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
            transaction.execute(
                "UPDATE products SET stock_quantity = stock_quantity + ?1, updated_at = ?2 WHERE id = ?3",
                params![quantity, timestamp, product_id],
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

fn load_sale_items(
    connection: &Connection,
    sale_id: &str,
) -> Result<Vec<SaleItemRecord>, ApplicationError> {
    let mut statement = connection.prepare(
        "SELECT id, product_id, product_name_snapshot, quantity, unit_purchase_price, unit_selling_price, line_total
         FROM sale_items
         WHERE sale_id = ?1",
    )?;
    let rows = statement.query_map(params![sale_id], |row| {
        Ok(SaleItemRecord {
            id: row.get(0)?,
            product_id: row.get(1)?,
            product_name_snapshot: row.get(2)?,
            quantity: row.get(3)?,
            unit_purchase_price: row.get(4)?,
            unit_selling_price: row.get(5)?,
            line_total: row.get(6)?,
        })
    })?;
    let mut items = Vec::new();
    for row_result in rows {
        items.push(row_result?);
    }
    Ok(items)
}

type RawSaleRow = (
    String,
    i64,
    Option<String>,
    Option<String>,
    i64,
    i64,
    i64,
    i64,
    String,
    String,
    Option<String>,
    String,
);

fn map_raw_sale_row(row: &rusqlite::Row<'_>) -> Result<RawSaleRow, rusqlite::Error> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
        row.get(8)?,
        row.get(9)?,
        row.get(10)?,
        row.get(11)?,
    ))
}

pub fn get_sale_by_id(
    database_handle: &DatabaseHandle,
    sale_id: &str,
) -> Result<Option<SaleRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let record_data = connection
            .query_row(
                "SELECT s.id, s.invoice_number, s.customer_id, c.full_name, s.subtotal_amount,
                        s.discount_amount, s.total_amount, s.paid_amount, s.payment_method,
                        s.status, s.notes, s.created_at
                 FROM sales s
                 LEFT JOIN customers c ON c.id = s.customer_id
                 WHERE s.id = ?1",
                params![sale_id],
                map_raw_sale_row,
            )
            .optional()?;

        match record_data {
            Some((
                id,
                invoice_number,
                customer_id,
                customer_name,
                subtotal_amount,
                discount_amount,
                total_amount,
                paid_amount,
                payment_raw,
                status_raw,
                notes,
                created_at,
            )) => {
                let items = load_sale_items(connection, &id)?;
                Ok(Some(SaleRecord {
                    id,
                    invoice_number,
                    customer_id,
                    customer_name,
                    subtotal_amount,
                    discount_amount,
                    total_amount,
                    paid_amount,
                    payment_method: PaymentMethod::parse_value(&payment_raw)
                        .unwrap_or(PaymentMethod::Cash),
                    status: SaleStatus::parse_value(&status_raw).unwrap_or(SaleStatus::Completed),
                    notes,
                    created_at,
                    items,
                }))
            }
            None => Ok(None),
        }
    })
}

pub fn list_recent_sales(
    database_handle: &DatabaseHandle,
    customer_id_filter: Option<&str>,
    limit: usize,
) -> Result<Vec<SaleRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT s.id, s.invoice_number, s.customer_id, c.full_name, s.subtotal_amount,
                    s.discount_amount, s.total_amount, s.paid_amount, s.payment_method,
                    s.status, s.notes, s.created_at
             FROM sales s
             LEFT JOIN customers c ON c.id = s.customer_id
             WHERE (?1 IS NULL OR s.customer_id = ?1)
             ORDER BY s.created_at DESC
             LIMIT ?2",
        )?;

        let rows = statement.query_map(params![customer_id_filter, limit as i64], map_raw_sale_row)?;
        let mut raw_records = Vec::new();
        for row_result in rows {
            raw_records.push(row_result?);
        }
        drop(statement);

        let mut sales = Vec::with_capacity(raw_records.len());
        for (
            id,
            invoice_number,
            customer_id,
            customer_name,
            subtotal_amount,
            discount_amount,
            total_amount,
            paid_amount,
            payment_raw,
            status_raw,
            notes,
            created_at,
        ) in raw_records
        {
            let items = load_sale_items(connection, &id)?;
            sales.push(SaleRecord {
                id,
                invoice_number,
                customer_id,
                customer_name,
                subtotal_amount,
                discount_amount,
                total_amount,
                paid_amount,
                payment_method: PaymentMethod::parse_value(&payment_raw)
                    .unwrap_or(PaymentMethod::Cash),
                status: SaleStatus::parse_value(&status_raw).unwrap_or(SaleStatus::Completed),
                notes,
                created_at,
                items,
            });
        }
        Ok(sales)
    })
}
