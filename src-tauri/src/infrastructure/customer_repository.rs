use crate::domain::error::ApplicationError;
use crate::domain::models::{
    CustomerInput, CustomerLedgerAdjustmentInput, CustomerLedgerEntryRecord, CustomerRecord,
};
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::{params, OptionalExtension, Row};
use uuid::Uuid;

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

pub fn upsert_customer(
    database_handle: &DatabaseHandle,
    input: &CustomerInput,
) -> Result<CustomerRecord, ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    let secondary_phone = input
        .secondary_phone
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);

    let customer_id = database_handle.with_connection(|connection| {
        match input.id.as_deref().filter(|value| !value.trim().is_empty()) {
            Some(existing_id) => {
                let updated = connection.execute(
                    "UPDATE customers
                     SET full_name = ?1, phone_number = ?2, secondary_phone = ?3, notes = ?4, updated_at = ?5
                     WHERE id = ?6",
                    params![
                        input.full_name.trim(),
                        input.phone_number.trim(),
                        secondary_phone,
                        notes,
                        timestamp,
                        existing_id
                    ],
                )?;
                if updated == 0 {
                    return Err(ApplicationError::NotFound(existing_id.to_string()));
                }
                Ok(existing_id.to_string())
            }
            None => {
                let new_id = Uuid::new_v4().to_string();
                connection.execute(
                    "INSERT INTO customers (id, full_name, phone_number, secondary_phone, notes, balance, is_archived, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, 0, 0, ?6, ?6)",
                    params![
                        new_id,
                        input.full_name.trim(),
                        input.phone_number.trim(),
                        secondary_phone,
                        notes,
                        timestamp
                    ],
                )?;
                Ok(new_id)
            }
        }
    })?;

    get_customer_by_id(database_handle, &customer_id)?
        .ok_or_else(|| ApplicationError::NotFound(customer_id))
}

pub fn set_customer_archived(
    database_handle: &DatabaseHandle,
    customer_id: &str,
    is_archived: bool,
) -> Result<(), ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    database_handle.with_connection(|connection| {
        let updated = connection.execute(
            "UPDATE customers SET is_archived = ?1, updated_at = ?2 WHERE id = ?3",
            params![if is_archived { 1 } else { 0 }, timestamp, customer_id],
        )?;
        if updated == 0 {
            return Err(ApplicationError::NotFound(customer_id.to_string()));
        }
        Ok(())
    })
}

pub fn record_customer_ledger_adjustment(
    database_handle: &DatabaseHandle,
    input: &CustomerLedgerAdjustmentInput,
) -> Result<CustomerRecord, ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    let entry_id = Uuid::new_v4().to_string();
    let balance_delta = if input.entry_kind == "payment" {
        -input.amount
    } else {
        input.amount
    };

    database_handle.with_transaction(|transaction| {
        let updated = transaction.execute(
            "UPDATE customers SET balance = balance + ?1, updated_at = ?2 WHERE id = ?3",
            params![balance_delta, timestamp, input.customer_id],
        )?;
        if updated == 0 {
            return Err(ApplicationError::NotFound(input.customer_id.clone()));
        }

        transaction.execute(
            "INSERT INTO customer_ledger_entries (id, customer_id, entry_kind, amount, reference_id, notes, created_at)
             VALUES (?1, ?2, ?3, ?4, NULL, ?5, ?6)",
            params![
                entry_id,
                input.customer_id,
                input.entry_kind,
                input.amount,
                input.notes.as_deref().map(str::trim),
                timestamp
            ],
        )?;
        Ok(())
    })?;

    get_customer_by_id(database_handle, &input.customer_id)?
        .ok_or_else(|| ApplicationError::NotFound(input.customer_id.clone()))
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
