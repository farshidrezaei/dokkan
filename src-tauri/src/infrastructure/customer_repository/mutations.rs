use super::queries::get_customer_by_id;
use crate::domain::error::ApplicationError;
use crate::domain::models::{CustomerInput, CustomerLedgerAdjustmentInput, CustomerRecord};
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::params;
use uuid::Uuid;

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

    let trimmed_phone = input.phone_number.trim();
    let customer_id = database_handle.with_connection(|connection| {
        match input.id.as_deref().filter(|value| !value.trim().is_empty()) {
            Some(existing_id) => {
                let duplicate_exists: bool = connection.query_row(
                    "SELECT EXISTS(SELECT 1 FROM customers WHERE phone_number = ?1 AND id != ?2)",
                    params![trimmed_phone, existing_id],
                    |row| row.get(0),
                )?;
                if duplicate_exists {
                    return Err(ApplicationError::Conflict {
                        translation_key: "errors.customerPhoneDuplicate",
                    });
                }

                let updated = connection.execute(
                    "UPDATE customers
                     SET full_name = ?1, phone_number = ?2, secondary_phone = ?3, notes = ?4, updated_at = ?5
                     WHERE id = ?6",
                    params![
                        input.full_name.trim(),
                        trimmed_phone,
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
                let duplicate_exists: bool = connection.query_row(
                    "SELECT EXISTS(SELECT 1 FROM customers WHERE phone_number = ?1)",
                    params![trimmed_phone],
                    |row| row.get(0),
                )?;
                if duplicate_exists {
                    return Err(ApplicationError::Conflict {
                        translation_key: "errors.customerPhoneDuplicate",
                    });
                }

                let new_id = Uuid::new_v4().to_string();
                connection.execute(
                    "INSERT INTO customers (id, full_name, phone_number, secondary_phone, notes, balance, is_archived, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, 0, 0, ?6, ?6)",
                    params![
                        new_id,
                        input.full_name.trim(),
                        trimmed_phone,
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

pub fn permanently_delete_customer(
    database_handle: &DatabaseHandle,
    customer_id: &str,
) -> Result<(), ApplicationError> {
    database_handle.with_transaction(|transaction| {
        transaction.execute(
            "DELETE FROM customer_ledger_entries WHERE customer_id = ?1",
            params![customer_id],
        )?;
        transaction.execute(
            "UPDATE sales SET customer_id = NULL WHERE customer_id = ?1",
            params![customer_id],
        )?;
        transaction.execute(
            "DELETE FROM repair_parts
             WHERE repair_ticket_id IN (SELECT id FROM repair_tickets WHERE customer_id = ?1)",
            params![customer_id],
        )?;
        transaction.execute(
            "DELETE FROM repair_tickets WHERE customer_id = ?1",
            params![customer_id],
        )?;
        let deleted =
            transaction.execute("DELETE FROM customers WHERE id = ?1", params![customer_id])?;
        if deleted == 0 {
            return Err(ApplicationError::NotFound(customer_id.to_string()));
        }
        Ok(())
    })
}
