use super::product_queries::map_product_row;
use super::stock_movements::{record_stock_movement_in_connection, StockMovementEntry};
use crate::domain::error::ApplicationError;
use crate::domain::models::{ProductInput, ProductRecord};
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

fn normalize_optional_string(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned)
}

pub fn upsert_product(
    database_handle: &DatabaseHandle,
    input: &ProductInput,
    stale_price_threshold_days: i64,
) -> Result<ProductRecord, ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    let normalized_barcode = normalize_optional_string(input.barcode.as_deref());
    let normalized_sku = normalize_optional_string(input.sku.as_deref());
    let normalized_category_id = normalize_optional_string(input.category_id.as_deref());
    let attributes_json = serde_json::to_string(&input.custom_attributes)
        .map_err(|_| ApplicationError::BackupFailed("serialize attributes failed".to_string()))?;

    let product_id = database_handle.with_transaction(|transaction| {
        if let Some(barcode) = normalized_barcode.as_deref() {
            let conflict_id: Option<String> = transaction
                .query_row(
                    "SELECT id FROM products WHERE barcode = ?1",
                    params![barcode],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(existing_id) = conflict_id {
                if input.id.as_deref() != Some(existing_id.as_str()) {
                    return Err(ApplicationError::Conflict {
                        translation_key: "errors.duplicateBarcode",
                    });
                }
            }
        }

        match input.id.as_deref().filter(|value| !value.trim().is_empty()) {
            Some(existing_id) => {
                let previous_row: Option<(i64, f64)> = transaction
                    .query_row(
                        "SELECT selling_price, stock_quantity FROM products WHERE id = ?1",
                        params![existing_id],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()?;
                let Some((previous_price, previous_stock)) = previous_row else {
                    return Err(ApplicationError::NotFound(existing_id.to_string()));
                };

                let price_changed = previous_price != input.selling_price;
                if price_changed {
                    let history_id = Uuid::new_v4().to_string();
                    transaction.execute(
                        "INSERT INTO price_history (id, product_id, previous_selling_price, new_selling_price, change_reason, created_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![
                            history_id,
                            existing_id,
                            previous_price,
                            input.selling_price,
                            "manual_edit",
                            timestamp
                        ],
                    )?;
                }

                transaction.execute(
                    "UPDATE products
                     SET category_id = ?1, sku = ?2, barcode = ?3, name = ?4, unit = ?5,
                         purchase_price = ?6, selling_price = ?7, stock_quantity = ?8,
                         minimum_stock_alert = ?9, custom_attributes_json = ?10,
                         price_updated_at = CASE WHEN ?11 = 1 THEN ?12 ELSE price_updated_at END,
                         updated_at = ?12
                     WHERE id = ?13",
                    params![
                        normalized_category_id,
                        normalized_sku,
                        normalized_barcode,
                        input.name.trim(),
                        input.unit.trim(),
                        input.purchase_price,
                        input.selling_price,
                        input.stock_quantity,
                        input.minimum_stock_alert,
                        attributes_json,
                        if price_changed { 1 } else { 0 },
                        timestamp,
                        existing_id
                    ],
                )?;

                let stock_delta = input.stock_quantity - previous_stock;
                if stock_delta.abs() > f64::EPSILON {
                    record_stock_movement_in_connection(
                        transaction,
                        StockMovementEntry {
                            product_id: existing_id,
                            movement_kind: "manual_adjustment",
                            quantity_delta: stock_delta,
                            quantity_after: input.stock_quantity,
                            reference_id: None,
                            notes: None,
                            timestamp: &timestamp,
                        },
                    )?;
                }

                Ok(existing_id.to_string())
            }
            None => {
                let new_id = Uuid::new_v4().to_string();
                transaction.execute(
                    "INSERT INTO products (
                        id, category_id, sku, barcode, name, unit,
                        purchase_price, selling_price, stock_quantity, minimum_stock_alert,
                        custom_attributes_json, price_updated_at, is_archived, created_at, updated_at
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 0, ?12, ?12)",
                    params![
                        new_id,
                        normalized_category_id,
                        normalized_sku,
                        normalized_barcode,
                        input.name.trim(),
                        input.unit.trim(),
                        input.purchase_price,
                        input.selling_price,
                        input.stock_quantity,
                        input.minimum_stock_alert,
                        attributes_json,
                        timestamp
                    ],
                )?;
                if input.stock_quantity > 0.0 {
                    record_stock_movement_in_connection(
                        transaction,
                        StockMovementEntry {
                            product_id: &new_id,
                            movement_kind: "initial_stock",
                            quantity_delta: input.stock_quantity,
                            quantity_after: input.stock_quantity,
                            reference_id: None,
                            notes: None,
                            timestamp: &timestamp,
                        },
                    )?;
                }
                Ok(new_id)
            }
        }
    })?;

    get_product_by_id(database_handle, &product_id, stale_price_threshold_days)?
        .ok_or_else(|| ApplicationError::NotFound(product_id))
}

pub fn get_product_by_id(
    database_handle: &DatabaseHandle,
    product_id: &str,
    stale_price_threshold_days: i64,
) -> Result<Option<ProductRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let record = connection
            .query_row(
                "SELECT p.id, p.category_id, c.name, p.sku, p.barcode, p.name, p.unit,
                        p.purchase_price, p.stock_quantity, p.minimum_stock_alert,
                        p.custom_attributes_json, p.price_updated_at, p.is_archived,
                        p.created_at, p.updated_at, p.selling_price
                 FROM products p
                 LEFT JOIN categories c ON c.id = p.category_id
                 WHERE p.id = ?1",
                params![product_id],
                |row| map_product_row(row, stale_price_threshold_days),
            )
            .optional()?;
        Ok(record)
    })
}

pub fn set_product_archived(
    database_handle: &DatabaseHandle,
    product_id: &str,
    is_archived: bool,
) -> Result<(), ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    database_handle.with_connection(|connection| {
        let updated = connection.execute(
            "UPDATE products SET is_archived = ?1, updated_at = ?2 WHERE id = ?3",
            params![if is_archived { 1 } else { 0 }, timestamp, product_id],
        )?;
        if updated == 0 {
            return Err(ApplicationError::NotFound(product_id.to_string()));
        }
        Ok(())
    })
}
