use crate::domain::error::ApplicationError;
use crate::domain::models::{
    CustomerLedgerEntryRecord, CustomerRecord, CustomerSearchFilter, CustomerSearchResult,
};
use crate::infrastructure::database::DatabaseHandle;
use rusqlite::{params, OptionalExtension, Row};

fn map_customer_row(row: &Row<'_>) -> Result<CustomerRecord, rusqlite::Error> {
    let archived_int: i64 = row.get(6)?;
    Ok(CustomerRecord {
        id: row.get(0)?,
        full_name: row.get(1)?,
        phone_number: row.get(2)?,
        secondary_phone: row.get(3)?,
        notes: row.get(4)?,
        balance: row.get(5)?,
        is_archived: archived_int != 0,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

pub fn list_customers(
    database_handle: &DatabaseHandle,
    include_archived: bool,
) -> Result<Vec<CustomerRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let query = if include_archived {
            "SELECT id, full_name, phone_number, secondary_phone, notes, balance, is_archived, created_at, updated_at
             FROM customers
             ORDER BY is_archived ASC, full_name ASC"
        } else {
            "SELECT id, full_name, phone_number, secondary_phone, notes, balance, is_archived, created_at, updated_at
             FROM customers
             WHERE is_archived = 0
             ORDER BY full_name ASC"
        };
        let mut statement = connection.prepare(query)?;
        let rows = statement.query_map([], map_customer_row)?;
        let mut customers = Vec::new();
        for row_result in rows {
            customers.push(row_result?);
        }
        Ok(customers)
    })
}

pub fn search_customers(
    database_handle: &DatabaseHandle,
    filter: &CustomerSearchFilter,
) -> Result<CustomerSearchResult, ApplicationError> {
    let query_pattern = filter
        .search_query
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"));
    let include_archived = if filter.include_archived { 1 } else { 0 };
    let debtors_only = if filter.debtors_only { 1 } else { 0 };
    let limit = filter.limit.clamp(1, 200) as i64;
    let offset = filter.offset as i64;

    database_handle.with_connection(|connection| {
        let total_receivables: i64 = connection.query_row(
            "SELECT COALESCE(SUM(CASE WHEN balance > 0 THEN balance ELSE 0 END), 0)
             FROM customers
             WHERE (?1 = 1 OR is_archived = 0)",
            params![include_archived],
            |row| row.get(0),
        )?;

        let where_clause = "WHERE is_archived = ?1
            AND (?2 = 0 OR balance > 0)
            AND (?3 IS NULL OR LOWER(full_name) LIKE LOWER(?3) OR LOWER(phone_number) LIKE LOWER(?3))";

        let count_sql = format!("SELECT COUNT(*) FROM customers {where_clause}");
        let total_count: i64 = connection.query_row(
            &count_sql,
            params![include_archived, debtors_only, query_pattern],
            |row| row.get(0),
        )?;

        let select_sql = format!(
            "SELECT id, full_name, phone_number, secondary_phone, notes, balance, is_archived, created_at, updated_at
             FROM customers
             {where_clause}
             ORDER BY is_archived ASC, full_name ASC
             LIMIT ?4 OFFSET ?5"
        );
        let mut statement = connection.prepare(&select_sql)?;
        let rows = statement.query_map(
            params![include_archived, debtors_only, query_pattern, limit, offset],
            map_customer_row,
        )?;
        let mut items = Vec::new();
        for row_result in rows {
            items.push(row_result?);
        }

        Ok(CustomerSearchResult {
            items,
            total_count: total_count.max(0) as usize,
            total_receivables,
        })
    })
}

pub fn get_customer_by_id(
    database_handle: &DatabaseHandle,
    customer_id: &str,
) -> Result<Option<CustomerRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let record = connection
            .query_row(
                "SELECT id, full_name, phone_number, secondary_phone, notes, balance, is_archived, created_at, updated_at
                 FROM customers
                 WHERE id = ?1",
                params![customer_id],
                map_customer_row,
            )
            .optional()?;
        Ok(record)
    })
}

pub fn find_customer_by_phone(
    database_handle: &DatabaseHandle,
    phone_number: &str,
) -> Result<Option<CustomerRecord>, ApplicationError> {
    let trimmed = phone_number.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    database_handle.with_connection(|connection| {
        let record = connection
            .query_row(
                "SELECT id, full_name, phone_number, secondary_phone, notes, balance, is_archived, created_at, updated_at
                 FROM customers
                 WHERE phone_number = ?1
                 LIMIT 1",
                params![trimmed],
                map_customer_row,
            )
            .optional()?;
        Ok(record)
    })
}

pub fn list_customer_ledger_entries(
    database_handle: &DatabaseHandle,
    customer_id: &str,
) -> Result<Vec<CustomerLedgerEntryRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT id, customer_id, entry_kind, amount, reference_id, notes, created_at
             FROM customer_ledger_entries
             WHERE customer_id = ?1
             ORDER BY created_at DESC
             LIMIT 100",
        )?;
        let rows = statement.query_map(params![customer_id], |row| {
            Ok(CustomerLedgerEntryRecord {
                id: row.get(0)?,
                customer_id: row.get(1)?,
                entry_kind: row.get(2)?,
                amount: row.get(3)?,
                reference_id: row.get(4)?,
                notes: row.get(5)?,
                created_at: row.get(6)?,
            })
        })?;
        let mut entries = Vec::new();
        for row_result in rows {
            entries.push(row_result?);
        }
        Ok(entries)
    })
}
