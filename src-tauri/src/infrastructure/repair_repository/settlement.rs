use super::queries::{get_repair_ticket_by_id, load_repair_parts};
use crate::domain::error::ApplicationError;
use crate::domain::models::{
    PaymentMethod, RepairSettlementInput, RepairStatus, RepairTicketRecord,
};
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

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
