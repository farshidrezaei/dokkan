use super::queries::{get_repair_ticket_by_id, load_repair_parts};
use crate::domain::error::ApplicationError;
use crate::domain::models::{
    PaymentMethod, RepairSettlementInput, RepairStatus, RepairTicketInput, RepairTicketRecord,
};
use crate::infrastructure::database::DatabaseHandle;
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
                transaction.execute(
                    "UPDATE products SET stock_quantity = stock_quantity + ?1, updated_at = ?2 WHERE id = ?3",
                    params![quantity, timestamp, product_id],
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

pub fn complete_repair_delivery(
    database_handle: &DatabaseHandle,
    input: &RepairSettlementInput,
) -> Result<RepairTicketRecord, ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    let updated_notes = input
        .technician_notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);

    database_handle.with_transaction(|transaction| {
        let ticket_row: Option<(String, String, i64)> = transaction
            .query_row(
                "SELECT status, customer_id, deposit_paid FROM repair_tickets WHERE id = ?1",
                params![input.ticket_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;

        let Some((status_raw, customer_id, deposit_paid)) = ticket_row else {
            return Err(ApplicationError::NotFound(input.ticket_id.clone()));
        };
        let current_status =
            RepairStatus::parse_value(&status_raw).unwrap_or(RepairStatus::Received);
        if matches!(
            current_status,
            RepairStatus::Delivered | RepairStatus::Cancelled
        ) {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.repairTicketClosed",
            });
        }

        let parts = load_repair_parts(transaction, &input.ticket_id)?;
        let parts_total: i64 = parts
            .iter()
            .map(|part| (part.quantity * (part.unit_selling_price as f64)).round() as i64)
            .sum();

        let total_cost = input.labor_fee.saturating_add(parts_total);
        let remaining_due_before_settlement = (total_cost - deposit_paid).max(0);
        let effective_settlement_paid = if input.payment_method == PaymentMethod::CreditLedger {
            0
        } else {
            input
                .settlement_paid_amount
                .min(remaining_due_before_settlement)
        };
        let unpaid_balance = (remaining_due_before_settlement - effective_settlement_paid).max(0);

        transaction.execute(
            "UPDATE repair_tickets
             SET status = ?1,
                 labor_fee = ?2,
                 settlement_paid_amount = ?3,
                 technician_notes = COALESCE(?4, technician_notes),
                 completed_at = COALESCE(completed_at, ?5),
                 delivered_at = ?5,
                 updated_at = ?5
             WHERE id = ?6",
            params![
                RepairStatus::Delivered.as_str(),
                input.labor_fee,
                effective_settlement_paid,
                updated_notes,
                timestamp,
                input.ticket_id
            ],
        )?;

        if unpaid_balance > 0 {
            transaction.execute(
                "UPDATE customers SET balance = balance + ?1, updated_at = ?2 WHERE id = ?3",
                params![unpaid_balance, timestamp, customer_id],
            )?;
            let ledger_id = Uuid::new_v4().to_string();
            transaction.execute(
                "INSERT INTO customer_ledger_entries (id, customer_id, entry_kind, amount, reference_id, notes, created_at)
                 VALUES (?1, ?2, 'repair_credit', ?3, ?4, ?5, ?6)",
                params![
                    ledger_id,
                    customer_id,
                    unpaid_balance,
                    input.ticket_id,
                    updated_notes,
                    timestamp
                ],
            )?;
        }

        Ok(())
    })?;

    get_repair_ticket_by_id(database_handle, &input.ticket_id)?
        .ok_or_else(|| ApplicationError::NotFound(input.ticket_id.clone()))
}
