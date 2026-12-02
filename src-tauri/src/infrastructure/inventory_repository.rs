use crate::domain::error::ApplicationError;
use crate::domain::models::{
    BulkPricePreviewItem, CategoryRecord, PriceHistoryRecord, ProductInput, ProductRecord,
};
use crate::domain::pricing::{calculate_adjusted_price, PriceRoundingStrategy};
use crate::infrastructure::database::DatabaseHandle;
use chrono::{DateTime, Duration, Utc};
use rusqlite::{params, OptionalExtension, Row};
use std::collections::HashMap;
use uuid::Uuid;

pub fn list_categories(
    database_handle: &DatabaseHandle,
) -> Result<Vec<CategoryRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT id, name, sort_order, created_at
             FROM categories
             ORDER BY sort_order ASC, name ASC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(CategoryRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                sort_order: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;

        let mut categories = Vec::new();
        for row_result in rows {
            categories.push(row_result?);
        }
        Ok(categories)
    })
}

pub fn create_category(
    database_handle: &DatabaseHandle,
    name: &str,
) -> Result<CategoryRecord, ApplicationError> {
    let trimmed_name = name.trim();
    let identifier = Uuid::new_v4().to_string();
    let timestamp = Utc::now().to_rfc3339();

    database_handle.with_connection(|connection| {
        let duplicate_count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM categories WHERE LOWER(name) = LOWER(?1)",
            params![trimmed_name],
            |row| row.get(0),
        )?;
        if duplicate_count > 0 {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.duplicateCategory",
            });
        }

        let next_sort_order: i64 = connection.query_row(
            "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM categories",
            [],
            |row| row.get(0),
        )?;

        connection.execute(
            "INSERT INTO categories (id, name, sort_order, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![identifier, trimmed_name, next_sort_order, timestamp],
        )?;

        Ok(CategoryRecord {
            id: identifier,
            name: trimmed_name.to_string(),
            sort_order: next_sort_order,
            created_at: timestamp,
        })
    })
}

pub fn rename_category(
    database_handle: &DatabaseHandle,
    category_id: &str,
    name: &str,
) -> Result<CategoryRecord, ApplicationError> {
    let trimmed_name = name.trim();

    database_handle.with_connection(|connection| {
        let duplicate_count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM categories WHERE LOWER(name) = LOWER(?1) AND id != ?2",
            params![trimmed_name, category_id],
            |row| row.get(0),
        )?;
        if duplicate_count > 0 {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.duplicateCategory",
            });
        }

        let updated_rows = connection.execute(
            "UPDATE categories SET name = ?1 WHERE id = ?2",
            params![trimmed_name, category_id],
        )?;
        if updated_rows == 0 {
            return Err(ApplicationError::NotFound(category_id.to_string()));
        }

        connection
            .query_row(
                "SELECT id, name, sort_order, created_at FROM categories WHERE id = ?1",
                params![category_id],
                |row| {
                    Ok(CategoryRecord {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        sort_order: row.get(2)?,
                        created_at: row.get(3)?,
                    })
                },
            )
            .map_err(ApplicationError::from)
    })
}

pub fn delete_category(
    database_handle: &DatabaseHandle,
    category_id: &str,
) -> Result<(), ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();

    database_handle.with_transaction(|transaction| {
        transaction.execute(
            "UPDATE products SET category_id = NULL, updated_at = ?1 WHERE category_id = ?2",
            params![timestamp, category_id],
        )?;

        let deleted_rows =
            transaction.execute("DELETE FROM categories WHERE id = ?1", params![category_id])?;
        if deleted_rows == 0 {
            return Err(ApplicationError::NotFound(category_id.to_string()));
        }

        Ok(())
    })
}

fn map_product_row(
    row: &Row<'_>,
    stale_price_threshold_days: i64,
) -> Result<ProductRecord, rusqlite::Error> {
    let attributes_raw: String = row.get(10)?;
    let custom_attributes: HashMap<String, String> =
        serde_json::from_str(&attributes_raw).unwrap_or_default();
    let price_updated_at: String = row.get(11)?;
    let stock_quantity: f64 = row.get(8)?;
    let minimum_stock_alert: f64 = row.get(9)?;
    let is_archived_int: i64 = row.get(12)?;

    let is_price_stale = compute_is_price_stale(&price_updated_at, stale_price_threshold_days);
    let is_low_stock = stock_quantity <= minimum_stock_alert;

    Ok(ProductRecord {
        id: row.get(0)?,
        category_id: row.get(1)?,
        category_name: row.get(2)?,
        sku: row.get(3)?,
        barcode: row.get(4)?,
        name: row.get(5)?,
        unit: row.get(6)?,
        purchase_price: row.get(7)?,
        selling_price: row.get(15)?,
        stock_quantity,
        minimum_stock_alert,
        custom_attributes,
        price_updated_at,
        is_price_stale,
        is_low_stock,
        is_archived: is_archived_int != 0,
        created_at: row.get(13)?,
        updated_at: row.get(14)?,
    })
}

pub fn compute_is_price_stale(price_updated_at: &str, threshold_days: i64) -> bool {
    if let Ok(parsed) = DateTime::parse_from_rfc3339(price_updated_at) {
        let cutoff = Utc::now() - Duration::days(threshold_days);
        return parsed.with_timezone(&Utc) < cutoff;
    }
    false
}

pub fn list_products(
    database_handle: &DatabaseHandle,
    include_archived: bool,
    stale_price_threshold_days: i64,
) -> Result<Vec<ProductRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let query = if include_archived {
            "SELECT p.id, p.category_id, c.name, p.sku, p.barcode, p.name, p.unit,
                    p.purchase_price, p.stock_quantity, p.minimum_stock_alert,
                    p.custom_attributes_json, p.price_updated_at, p.is_archived,
                    p.created_at, p.updated_at, p.selling_price
             FROM products p
             LEFT JOIN categories c ON c.id = p.category_id
             ORDER BY p.is_archived ASC, p.name ASC"
        } else {
            "SELECT p.id, p.category_id, c.name, p.sku, p.barcode, p.name, p.unit,
                    p.purchase_price, p.stock_quantity, p.minimum_stock_alert,
                    p.custom_attributes_json, p.price_updated_at, p.is_archived,
                    p.created_at, p.updated_at, p.selling_price
             FROM products p
             LEFT JOIN categories c ON c.id = p.category_id
             WHERE p.is_archived = 0
             ORDER BY p.name ASC"
        };

        let mut statement = connection.prepare(query)?;
        let rows = statement.query_map([], |row| map_product_row(row, stale_price_threshold_days))?;
        let mut products = Vec::new();
        for row_result in rows {
            products.push(row_result?);
        }
        Ok(products)
    })
}

pub fn find_product_by_barcode(
    database_handle: &DatabaseHandle,
    barcode: &str,
    stale_price_threshold_days: i64,
) -> Result<Option<ProductRecord>, ApplicationError> {
    let trimmed = barcode.trim();
    database_handle.with_connection(|connection| {
        let record = connection
            .query_row(
                "SELECT p.id, p.category_id, c.name, p.sku, p.barcode, p.name, p.unit,
                        p.purchase_price, p.stock_quantity, p.minimum_stock_alert,
                        p.custom_attributes_json, p.price_updated_at, p.is_archived,
                        p.created_at, p.updated_at, p.selling_price
                 FROM products p
                 LEFT JOIN categories c ON c.id = p.category_id
                 WHERE p.barcode = ?1 AND p.is_archived = 0",
                params![trimmed],
                |row| map_product_row(row, stale_price_threshold_days),
            )
            .optional()?;
        Ok(record)
    })
}

pub fn upsert_product(
    database_handle: &DatabaseHandle,
    input: &ProductInput,
    stale_price_threshold_days: i64,
) -> Result<ProductRecord, ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    let normalized_barcode = input
        .barcode
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let normalized_sku = input
        .sku
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let normalized_category_id = input
        .category_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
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
                let previous_selling_price: Option<i64> = transaction
                    .query_row(
                        "SELECT selling_price FROM products WHERE id = ?1",
                        params![existing_id],
                        |row| row.get(0),
                    )
                    .optional()?;
                let Some(previous_price) = previous_selling_price else {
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

pub fn preview_bulk_price_update(
    database_handle: &DatabaseHandle,
    category_id: Option<&str>,
    percentage_change: f64,
    rounding_strategy: PriceRoundingStrategy,
    should_only_update_stale: bool,
    stale_price_threshold_days: i64,
) -> Result<Vec<BulkPricePreviewItem>, ApplicationError> {
    let products = list_products(database_handle, false, stale_price_threshold_days)?;
    let mut previews = Vec::new();

    for product in products {
        if let Some(target_category) = category_id.filter(|value| !value.trim().is_empty()) {
            if product.category_id.as_deref() != Some(target_category) {
                continue;
            }
        }
        if should_only_update_stale && !product.is_price_stale {
            continue;
        }

        let adjusted = calculate_adjusted_price(
            product.selling_price,
            percentage_change,
            rounding_strategy,
        )?;
        previews.push(BulkPricePreviewItem {
            product_id: product.id,
            product_name: product.name,
            current_selling_price: product.selling_price,
            adjusted_selling_price: adjusted,
        });
    }

    Ok(previews)
}

pub fn apply_bulk_price_update(
    database_handle: &DatabaseHandle,
    category_id: Option<&str>,
    percentage_change: f64,
    rounding_strategy: PriceRoundingStrategy,
    should_only_update_stale: bool,
    stale_price_threshold_days: i64,
) -> Result<usize, ApplicationError> {
    let previews = preview_bulk_price_update(
        database_handle,
        category_id,
        percentage_change,
        rounding_strategy,
        should_only_update_stale,
        stale_price_threshold_days,
    )?;

    let timestamp = Utc::now().to_rfc3339();
    let reason = format!("bulk_inflation:{percentage_change}");

    database_handle.with_transaction(|transaction| {
        for item in &previews {
            let history_id = Uuid::new_v4().to_string();
            transaction.execute(
                "INSERT INTO price_history (id, product_id, previous_selling_price, new_selling_price, change_reason, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    history_id,
                    item.product_id,
                    item.current_selling_price,
                    item.adjusted_selling_price,
                    reason,
                    timestamp
                ],
            )?;

            transaction.execute(
                "UPDATE products
                 SET selling_price = ?1, price_updated_at = ?2, updated_at = ?2
                 WHERE id = ?3",
                params![item.adjusted_selling_price, timestamp, item.product_id],
            )?;
        }
        Ok(previews.len())
    })
}

pub fn list_price_history(
    database_handle: &DatabaseHandle,
    product_id: &str,
) -> Result<Vec<PriceHistoryRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT id, product_id, previous_selling_price, new_selling_price, change_reason, created_at
             FROM price_history
             WHERE product_id = ?1
             ORDER BY created_at DESC
             LIMIT 30",
        )?;
        let rows = statement.query_map(params![product_id], |row| {
            Ok(PriceHistoryRecord {
                id: row.get(0)?,
                product_id: row.get(1)?,
                previous_selling_price: row.get(2)?,
                new_selling_price: row.get(3)?,
                change_reason: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?;
        let mut history = Vec::new();
        for row_result in rows {
            history.push(row_result?);
        }
        Ok(history)
    })
}
