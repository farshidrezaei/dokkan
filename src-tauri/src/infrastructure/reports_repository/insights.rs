use crate::domain::error::ApplicationError;
use crate::domain::models::{InventoryValuationSummary, SaleStatus, TopSellingProductStat};
use crate::infrastructure::database::DatabaseHandle;
use rusqlite::params;

pub fn compute_inventory_valuation(
    database_handle: &DatabaseHandle,
) -> Result<InventoryValuationSummary, ApplicationError> {
    database_handle.with_connection(|connection| {
        connection
            .query_row(
                "SELECT COUNT(*),
                        COALESCE(SUM(stock_quantity), 0.0),
                        COALESCE(SUM(CAST(ROUND(stock_quantity * purchase_price) AS INTEGER)), 0),
                        COALESCE(SUM(CAST(ROUND(stock_quantity * selling_price) AS INTEGER)), 0)
                 FROM products
                 WHERE is_archived = 0",
                [],
                |row| {
                    let count: i64 = row.get(0)?;
                    Ok(InventoryValuationSummary {
                        total_products_count: count.max(0) as usize,
                        total_stock_units: row.get(1)?,
                        total_cost_value: row.get(2)?,
                        total_retail_value: row.get(3)?,
                    })
                },
            )
            .map_err(ApplicationError::from)
    })
}

pub fn list_top_selling_products(
    database_handle: &DatabaseHandle,
    limit: usize,
) -> Result<Vec<TopSellingProductStat>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT si.product_id,
                    MAX(si.product_name_snapshot) AS product_name,
                    SUM(si.quantity) AS total_quantity,
                    SUM(si.line_total) AS total_revenue
             FROM sale_items si
             INNER JOIN sales s ON s.id = si.sale_id
             WHERE s.status = ?1
             GROUP BY si.product_id
             ORDER BY total_quantity DESC, total_revenue DESC
             LIMIT ?2",
        )?;

        let rows = statement.query_map(
            params![SaleStatus::Completed.as_str(), limit as i64],
            |row| {
                Ok(TopSellingProductStat {
                    product_id: row.get(0)?,
                    product_name: row.get(1)?,
                    total_quantity_sold: row.get(2)?,
                    total_revenue: row.get(3)?,
                })
            },
        )?;

        let mut stats = Vec::new();
        for row_result in rows {
            stats.push(row_result?);
        }
        Ok(stats)
    })
}
