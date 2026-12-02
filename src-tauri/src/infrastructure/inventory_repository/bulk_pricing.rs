use super::product_queries::list_products;
use crate::domain::error::ApplicationError;
use crate::domain::models::{BulkPricePreviewItem, PriceHistoryRecord};
use crate::domain::pricing::{calculate_adjusted_price, PriceRoundingStrategy};
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::params;
use uuid::Uuid;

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
