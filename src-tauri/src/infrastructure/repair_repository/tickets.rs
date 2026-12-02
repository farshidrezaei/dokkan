use super::queries::get_repair_ticket_by_id;
use crate::domain::error::ApplicationError;
use crate::domain::models::{RepairStatus, RepairTicketInput, RepairTicketRecord};
use crate::infrastructure::database::DatabaseHandle;
use crate::infrastructure::inventory_repository::{
    record_stock_movement_in_connection, StockMovementEntry,
};
use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

pub fn upsert_repair_ticket(
    database_handle: &DatabaseHandle,
    input: &RepairTicketInput,
) -> Result<RepairTicketRecord, ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    let device_serial = input
        .device_serial
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let technician_notes = input
        .technician_notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);

    let ticket_id = database_handle.with_transaction(|transaction| {
        let customer_exists: i64 = transaction.query_row(
            "SELECT COUNT(*) FROM customers WHERE id = ?1",
            params![input.customer_id],
            |row| row.get(0),
        )?;
        if customer_exists == 0 {
            return Err(ApplicationError::NotFound(input.customer_id.clone()));
        }

        match input.id.as_deref().filter(|value| !value.trim().is_empty()) {
            Some(existing_id) => {
                let updated = transaction.execute(
                    "UPDATE repair_tickets
                     SET customer_id = ?1, device_name = ?2, device_serial = ?3,
                         reported_issue = ?4, technician_notes = ?5, estimated_cost = ?6,
                         labor_fee = ?7, deposit_paid = ?8, updated_at = ?9
                     WHERE id = ?10",
                    params![
                        input.customer_id,
                        input.device_name.trim(),
                        device_serial,
                        input.reported_issue.trim(),
                        technician_notes,
                        input.estimated_cost,
                        input.labor_fee,
                        input.deposit_paid,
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
                let next_ticket_number: i64 = transaction.query_row(
                    "SELECT COALESCE(MAX(ticket_number), 2000) + 1 FROM repair_tickets",
                    [],
                    |row| row.get(0),
                )?;

                transaction.execute(
                    "INSERT INTO repair_tickets (
                        id, ticket_number, customer_id, device_name, device_serial,
                        reported_issue, technician_notes, status, estimated_cost,
                        labor_fee, deposit_paid, received_at, completed_at, delivered_at, updated_at
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, NULL, NULL, ?12)",
                    params![
                        new_id,
                        next_ticket_number,
                        input.customer_id,
                        input.device_name.trim(),
                        device_serial,
                        input.reported_issue.trim(),
                        technician_notes,
                        RepairStatus::Received.as_str(),
                        input.estimated_cost,
                        input.labor_fee,
                        input.deposit_paid,
                        timestamp
                    ],
                )?;
                Ok(new_id)
            }
        }
    })?;

    get_repair_ticket_by_id(database_handle, &ticket_id)?
        .ok_or_else(|| ApplicationError::NotFound(ticket_id))
}

pub fn update_repair_status(
    database_handle: &DatabaseHandle,
    ticket_id: &str,
    next_status: RepairStatus,
) -> Result<RepairTicketRecord, ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    database_handle.with_transaction(|transaction| {
        let current_status_raw: Option<String> = transaction
            .query_row(
                "SELECT status FROM repair_tickets WHERE id = ?1",
                params![ticket_id],
                |row| row.get(0),
            )
            .optional()?;

        let Some(current_status_str) = current_status_raw else {
            return Err(ApplicationError::NotFound(ticket_id.to_string()));
        };
        let current_status =
            RepairStatus::parse_value(&current_status_str).unwrap_or(RepairStatus::Received);
        if matches!(
            current_status,
            RepairStatus::Delivered | RepairStatus::Cancelled
        ) {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.repairTicketClosed",
            });
        }

        if next_status == RepairStatus::Cancelled {
            let mut parts_statement = transaction.prepare(
                "SELECT product_id, quantity FROM repair_parts WHERE repair_ticket_id = ?1",
            )?;
            let part_rows = parts_statement.query_map(params![ticket_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?))
            })?;
            let mut parts_to_restore = Vec::new();
            for row_result in part_rows {
                parts_to_restore.push(row_result?);
            }
            drop(parts_statement);

            for (product_id, quantity) in parts_to_restore {
                let current_stock: f64 = transaction.query_row(
                    "SELECT stock_quantity FROM products WHERE id = ?1",
                    params![product_id],
                    |row| row.get(0),
                )?;
                let next_stock = current_stock + quantity;
                transaction.execute(
                    "UPDATE products SET stock_quantity = ?1, updated_at = ?2 WHERE id = ?3",
                    params![next_stock, timestamp, product_id],
                )?;
                record_stock_movement_in_connection(
                    transaction,
                    StockMovementEntry {
                        product_id: &product_id,
                        movement_kind: "repair_cancel_restore",
                        quantity_delta: quantity,
                        quantity_after: next_stock,
                        reference_id: Some(ticket_id),
                        notes: None,
                        timestamp: &timestamp,
                    },
                )?;
            }
            transaction.execute(
                "DELETE FROM repair_parts WHERE repair_ticket_id = ?1",
                params![ticket_id],
            )?;
        }

        let completed_at_value = if next_status == RepairStatus::ReadyForPickup {
            Some(timestamp.clone())
        } else {
            None
        };
        let delivered_at_value = if next_status == RepairStatus::Delivered {
            Some(timestamp.clone())
        } else {
            None
        };

        transaction.execute(
            "UPDATE repair_tickets
             SET status = ?1,
                 completed_at = COALESCE(?2, completed_at),
                 delivered_at = COALESCE(?3, delivered_at),
                 updated_at = ?4
             WHERE id = ?5",
            params![
                next_status.as_str(),
                completed_at_value,
                delivered_at_value,
                timestamp,
                ticket_id
            ],
        )?;
        Ok(())
    })?;

    get_repair_ticket_by_id(database_handle, ticket_id)?
        .ok_or_else(|| ApplicationError::NotFound(ticket_id.to_string()))
}
