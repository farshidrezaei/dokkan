use crate::domain::error::ApplicationError;
use crate::domain::models::{PagedResult, ProductRecord, ProductSearchFilter};
use crate::infrastructure::database::DatabaseHandle;
use chrono::{DateTime, Duration, Utc};
use rusqlite::{params, OptionalExtension, Row};
use std::collections::HashMap;

pub(super) fn map_product_row(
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
        let rows =
            statement.query_map([], |row| map_product_row(row, stale_price_threshold_days))?;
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

pub fn search_products(
    database_handle: &DatabaseHandle,
    filter: &ProductSearchFilter,
    stale_price_threshold_days: i64,
) -> Result<PagedResult<ProductRecord>, ApplicationError> {
    let query_pattern = filter
        .search_query
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"));
    let category_filter = filter
        .category_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let stale_cutoff = (Utc::now() - Duration::days(stale_price_threshold_days)).to_rfc3339();
    let limit = filter.limit.clamp(1, 200) as i64;
    let offset = filter.offset as i64;

    let where_clause = "WHERE p.is_archived = ?1
        AND (?2 IS NULL OR p.category_id = ?2)
        AND (?3 = 0 OR p.price_updated_at < ?4)
        AND (?5 = 0 OR p.stock_quantity <= p.minimum_stock_alert)
        AND (?6 = 0 OR p.stock_quantity > 0)
        AND (?7 IS NULL OR LOWER(p.name) LIKE LOWER(?7) OR LOWER(COALESCE(p.sku, '')) LIKE LOWER(?7) OR LOWER(COALESCE(p.barcode, '')) LIKE LOWER(?7))";

    database_handle.with_connection(|connection| {
        let count_sql = format!("SELECT COUNT(*) FROM products p {where_clause}");
        let total_count: i64 = connection.query_row(
            &count_sql,
            params![
                if filter.include_archived { 1 } else { 0 },
                category_filter,
                if filter.only_stale_prices { 1 } else { 0 },
                stale_cutoff,
                if filter.only_low_stock { 1 } else { 0 },
                if filter.in_stock_only { 1 } else { 0 },
                query_pattern
            ],
            |row| row.get(0),
        )?;

        let select_sql = format!(
            "SELECT p.id, p.category_id, c.name, p.sku, p.barcode, p.name, p.unit,
                    p.purchase_price, p.stock_quantity, p.minimum_stock_alert,
                    p.custom_attributes_json, p.price_updated_at, p.is_archived,
                    p.created_at, p.updated_at, p.selling_price
             FROM products p
             LEFT JOIN categories c ON c.id = p.category_id
             {where_clause}
             ORDER BY p.is_archived ASC, p.name ASC
             LIMIT ?8 OFFSET ?9"
        );
        let mut statement = connection.prepare(&select_sql)?;
        let rows = statement.query_map(
            params![
                if filter.include_archived { 1 } else { 0 },
                category_filter,
                if filter.only_stale_prices { 1 } else { 0 },
                stale_cutoff,
                if filter.only_low_stock { 1 } else { 0 },
                if filter.in_stock_only { 1 } else { 0 },
                query_pattern,
                limit,
                offset
            ],
            |row| map_product_row(row, stale_price_threshold_days),
        )?;

        let mut items = Vec::new();
        for row_result in rows {
            items.push(row_result?);
        }

        Ok(PagedResult {
            items,
            total_count: total_count.max(0) as usize,
        })
    })
}
