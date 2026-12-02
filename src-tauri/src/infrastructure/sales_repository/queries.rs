use crate::domain::error::ApplicationError;
use crate::domain::models::{PagedResult, PaymentMethod, SaleItemRecord, SaleRecord, SaleStatus};
use crate::infrastructure::database::DatabaseHandle;
use rusqlite::{params, Connection, OptionalExtension};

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

fn build_sale_record(
    connection: &Connection,
    raw: RawSaleRow,
) -> Result<SaleRecord, ApplicationError> {
    let (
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
    ) = raw;
    let items = load_sale_items(connection, &id)?;
    Ok(SaleRecord {
        id,
        invoice_number,
        customer_id,
        customer_name,
        subtotal_amount,
        discount_amount,
        total_amount,
        paid_amount,
        payment_method: PaymentMethod::parse_value(&payment_raw).unwrap_or(PaymentMethod::Cash),
        status: SaleStatus::parse_value(&status_raw).unwrap_or(SaleStatus::Completed),
        notes,
        created_at,
        items,
    })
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
            Some(raw) => Ok(Some(build_sale_record(connection, raw)?)),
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
        for raw in raw_records {
            sales.push(build_sale_record(connection, raw)?);
        }
        Ok(sales)
    })
}

pub fn search_sales(
    database_handle: &DatabaseHandle,
    search_query: Option<&str>,
    limit: usize,
    offset: usize,
) -> Result<PagedResult<SaleRecord>, ApplicationError> {
    let trimmed = search_query
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"));

    database_handle.with_connection(|connection| {
        let total_count: i64 = connection.query_row(
            "SELECT COUNT(*)
             FROM sales s
             LEFT JOIN customers c ON c.id = s.customer_id
             WHERE (?1 IS NULL OR CAST(s.invoice_number AS TEXT) LIKE ?1 OR LOWER(COALESCE(c.full_name, '')) LIKE LOWER(?1))",
            params![trimmed],
            |row| row.get(0),
        )?;

        let mut statement = connection.prepare(
            "SELECT s.id, s.invoice_number, s.customer_id, c.full_name, s.subtotal_amount,
                    s.discount_amount, s.total_amount, s.paid_amount, s.payment_method,
                    s.status, s.notes, s.created_at
             FROM sales s
             LEFT JOIN customers c ON c.id = s.customer_id
             WHERE (?1 IS NULL OR CAST(s.invoice_number AS TEXT) LIKE ?1 OR LOWER(COALESCE(c.full_name, '')) LIKE LOWER(?1))
             ORDER BY s.created_at DESC
             LIMIT ?2 OFFSET ?3",
        )?;

        let rows = statement.query_map(
            params![trimmed, limit as i64, offset as i64],
            map_raw_sale_row,
        )?;
        let mut raw_records = Vec::new();
        for row_result in rows {
            raw_records.push(row_result?);
        }
        drop(statement);

        let mut items = Vec::with_capacity(raw_records.len());
        for raw in raw_records {
            items.push(build_sale_record(connection, raw)?);
        }
        Ok(PagedResult {
            items,
            total_count: total_count.max(0) as usize,
        })
    })
}
