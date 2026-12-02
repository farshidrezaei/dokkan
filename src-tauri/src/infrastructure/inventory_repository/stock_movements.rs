use crate::domain::error::ApplicationError;
use crate::domain::models::{
    CreatePurchaseInvoiceInput, PurchaseInvoiceItemRecord, PurchaseInvoiceRecord,
    StockMovementRecord,
};
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

pub struct StockMovementEntry<'a> {
    pub product_id: &'a str,
    pub movement_kind: &'a str,
    pub quantity_delta: f64,
    pub quantity_after: f64,
    pub reference_id: Option<&'a str>,
    pub notes: Option<&'a str>,
    pub timestamp: &'a str,
}

pub fn record_stock_movement_in_connection(
    connection: &Connection,
    entry: StockMovementEntry<'_>,
) -> Result<(), ApplicationError> {
    let identifier = Uuid::new_v4().to_string();
    connection.execute(
        "INSERT INTO stock_movements (
            id, product_id, movement_kind, quantity_delta, quantity_after,
            reference_id, notes, created_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            identifier,
            entry.product_id,
            entry.movement_kind,
            entry.quantity_delta,
            entry.quantity_after,
            entry.reference_id,
            entry.notes,
            entry.timestamp
        ],
    )?;
    Ok(())
}

pub fn list_stock_movements(
    database_handle: &DatabaseHandle,
    product_id: &str,
    limit: usize,
) -> Result<Vec<StockMovementRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT id, product_id, movement_kind, quantity_delta, quantity_after,
                    reference_id, notes, created_at
             FROM stock_movements
             WHERE product_id = ?1
             ORDER BY created_at DESC
             LIMIT ?2",
        )?;
        let rows = statement.query_map(params![product_id, limit as i64], |row| {
            Ok(StockMovementRecord {
                id: row.get(0)?,
                product_id: row.get(1)?,
                movement_kind: row.get(2)?,
                quantity_delta: row.get(3)?,
                quantity_after: row.get(4)?,
                reference_id: row.get(5)?,
                notes: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?;
        let mut movements = Vec::new();
        for row_result in rows {
            movements.push(row_result?);
        }
        Ok(movements)
    })
}

pub fn create_purchase_invoice(
    database_handle: &DatabaseHandle,
    input: &CreatePurchaseInvoiceInput,
) -> Result<PurchaseInvoiceRecord, ApplicationError> {
    let invoice_id = Uuid::new_v4().to_string();
    let timestamp = Utc::now().to_rfc3339();
    let normalized_notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);

    let (invoice_number, total_amount, items) = database_handle.with_transaction(|transaction| {
        let next_number: i64 = transaction.query_row(
            "SELECT COALESCE(MAX(invoice_number), 5000) + 1 FROM purchase_invoices",
            [],
            |row| row.get(0),
        )?;

        transaction.execute(
            "INSERT INTO purchase_invoices (id, invoice_number, supplier_name, total_amount, notes, created_at)
             VALUES (?1, ?2, ?3, 0, ?4, ?5)",
            params![
                invoice_id,
                next_number,
                input.supplier_name.trim(),
                normalized_notes,
                timestamp
            ],
        )?;

        let mut total: i64 = 0;
        let mut created_items = Vec::with_capacity(input.items.len());

        for item in &input.items {
            let product_row: Option<(String, f64)> = transaction
                .query_row(
                    "SELECT name, stock_quantity FROM products WHERE id = ?1 AND is_archived = 0",
                    params![item.product_id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;

            let Some((product_name, current_stock)) = product_row else {
                return Err(ApplicationError::NotFound(item.product_id.clone()));
            };

            let line_total = (item.quantity * (item.unit_purchase_price as f64)).round() as i64;
            total = total.saturating_add(line_total);
            let next_stock = current_stock + item.quantity;

            transaction.execute(
                "UPDATE products
                 SET stock_quantity = ?1, purchase_price = ?2, updated_at = ?3
                 WHERE id = ?4",
                params![next_stock, item.unit_purchase_price, timestamp, item.product_id],
            )?;

            record_stock_movement_in_connection(
                transaction,
                StockMovementEntry {
                    product_id: &item.product_id,
                    movement_kind: "purchase_in",
                    quantity_delta: item.quantity,
                    quantity_after: next_stock,
                    reference_id: Some(&invoice_id),
                    notes: Some(input.supplier_name.trim()),
                    timestamp: &timestamp,
                },
            )?;

            let item_id = Uuid::new_v4().to_string();
            transaction.execute(
                "INSERT INTO purchase_invoice_items (
                    id, purchase_invoice_id, product_id, product_name_snapshot,
                    quantity, unit_purchase_price, line_total
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    item_id,
                    invoice_id,
                    item.product_id,
                    product_name,
                    item.quantity,
                    item.unit_purchase_price,
                    line_total
                ],
            )?;

            created_items.push(PurchaseInvoiceItemRecord {
                id: item_id,
                product_id: item.product_id.clone(),
                product_name_snapshot: product_name,
                quantity: item.quantity,
                unit_purchase_price: item.unit_purchase_price,
                line_total,
            });
        }

        transaction.execute(
            "UPDATE purchase_invoices SET total_amount = ?1 WHERE id = ?2",
            params![total, invoice_id],
        )?;

        Ok((next_number, total, created_items))
    })?;

    Ok(PurchaseInvoiceRecord {
        id: invoice_id,
        invoice_number,
        supplier_name: input.supplier_name.trim().to_string(),
        total_amount,
        notes: normalized_notes,
        created_at: timestamp,
        items,
    })
}

pub fn list_purchase_invoices(
    database_handle: &DatabaseHandle,
    limit: usize,
) -> Result<Vec<PurchaseInvoiceRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT id, invoice_number, supplier_name, total_amount, notes, created_at
             FROM purchase_invoices
             ORDER BY created_at DESC
             LIMIT ?1",
        )?;
        let rows = statement.query_map(params![limit as i64], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
            ))
        })?;
        let mut raw_invoices = Vec::new();
        for row_result in rows {
            raw_invoices.push(row_result?);
        }
        drop(statement);

        let mut invoices = Vec::with_capacity(raw_invoices.len());
        for (id, invoice_number, supplier_name, total_amount, notes, created_at) in raw_invoices {
            let mut item_statement = connection.prepare(
                "SELECT id, product_id, product_name_snapshot, quantity, unit_purchase_price, line_total
                 FROM purchase_invoice_items
                 WHERE purchase_invoice_id = ?1",
            )?;
            let item_rows = item_statement.query_map(params![id], |row| {
                Ok(PurchaseInvoiceItemRecord {
                    id: row.get(0)?,
                    product_id: row.get(1)?,
                    product_name_snapshot: row.get(2)?,
                    quantity: row.get(3)?,
                    unit_purchase_price: row.get(4)?,
                    line_total: row.get(5)?,
                })
            })?;
            let mut items = Vec::new();
            for item_result in item_rows {
                items.push(item_result?);
            }
            invoices.push(PurchaseInvoiceRecord {
                id,
                invoice_number,
                supplier_name,
                total_amount,
                notes,
                created_at,
                items,
            });
        }
        Ok(invoices)
    })
}
