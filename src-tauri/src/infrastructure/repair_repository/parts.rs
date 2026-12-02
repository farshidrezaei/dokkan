use super::queries::get_repair_ticket_by_id;
use crate::domain::error::ApplicationError;
use crate::domain::models::{RepairPartInput, RepairStatus, RepairTicketRecord};
use crate::infrastructure::database::DatabaseHandle;
use crate::infrastructure::inventory_repository::{
    record_stock_movement_in_connection, StockMovementEntry,
};
use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

pub fn attach_repair_part(
    database_handle: &DatabaseHandle,
    input: &RepairPartInput,
) -> Result<RepairTicketRecord, ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    let part_id = Uuid::new_v4().to_string();

    database_handle.with_transaction(|transaction| {
        let ticket_status_raw: Option<String> = transaction
            .query_row(
                "SELECT status FROM repair_tickets WHERE id = ?1",
                params![input.repair_ticket_id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(status_raw) = ticket_status_raw else {
            return Err(ApplicationError::NotFound(input.repair_ticket_id.clone()));
        };
        if matches!(
            RepairStatus::parse_value(&status_raw),
            Some(RepairStatus::Delivered | RepairStatus::Cancelled)
        ) {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.repairTicketClosed",
            });
        }

        let product_row: Option<(String, i64, i64, f64)> = transaction
            .query_row(
                "SELECT name, purchase_price, selling_price, stock_quantity
                 FROM products
                 WHERE id = ?1 AND is_archived = 0",
                params![input.product_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;

        let Some((product_name, purchase_price, selling_price, current_stock)) = product_row else {
            return Err(ApplicationError::NotFound(input.product_id.clone()));
        };
        if current_stock < input.quantity {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.insufficientStock",
            });
        }

        transaction.execute(
            "INSERT INTO repair_parts (
                id, repair_ticket_id, product_id, product_name_snapshot,
                quantity, unit_purchase_price, unit_selling_price, created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                part_id,
                input.repair_ticket_id,
                input.product_id,
                product_name,
                input.quantity,
                purchase_price,
                selling_price,
                timestamp
            ],
        )?;

        let next_stock = current_stock - input.quantity;
        transaction.execute(
            "UPDATE products SET stock_quantity = ?1, updated_at = ?2 WHERE id = ?3",
            params![next_stock, timestamp, input.product_id],
        )?;
        record_stock_movement_in_connection(
            transaction,
            StockMovementEntry {
                product_id: &input.product_id,
                movement_kind: "repair_part_out",
                quantity_delta: -input.quantity,
                quantity_after: next_stock,
                reference_id: Some(&input.repair_ticket_id),
                notes: None,
                timestamp: &timestamp,
            },
        )?;

        transaction.execute(
            "UPDATE repair_tickets SET updated_at = ?1 WHERE id = ?2",
            params![timestamp, input.repair_ticket_id],
        )?;

        Ok(())
    })?;

    get_repair_ticket_by_id(database_handle, &input.repair_ticket_id)?
        .ok_or_else(|| ApplicationError::NotFound(input.repair_ticket_id.clone()))
}

pub fn remove_repair_part(
    database_handle: &DatabaseHandle,
    part_id: &str,
) -> Result<RepairTicketRecord, ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    let ticket_id = database_handle.with_transaction(|transaction| {
        let part_row: Option<(String, String, f64, String)> = transaction
            .query_row(
                "SELECT rp.repair_ticket_id, rp.product_id, rp.quantity, rt.status
                 FROM repair_parts rp
                 INNER JOIN repair_tickets rt ON rt.id = rp.repair_ticket_id
                 WHERE rp.id = ?1",
                params![part_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;

        let Some((ticket_id, product_id, quantity, status_raw)) = part_row else {
            return Err(ApplicationError::NotFound(part_id.to_string()));
        };
        if matches!(
            RepairStatus::parse_value(&status_raw),
            Some(RepairStatus::Delivered | RepairStatus::Cancelled)
        ) {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.repairTicketClosed",
            });
        }

        transaction.execute("DELETE FROM repair_parts WHERE id = ?1", params![part_id])?;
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
                movement_kind: "repair_part_restore",
                quantity_delta: quantity,
                quantity_after: next_stock,
                reference_id: Some(&ticket_id),
                notes: None,
                timestamp: &timestamp,
            },
        )?;
        transaction.execute(
            "UPDATE repair_tickets SET updated_at = ?1 WHERE id = ?2",
            params![timestamp, ticket_id],
        )?;
        Ok(ticket_id)
    })?;

    get_repair_ticket_by_id(database_handle, &ticket_id)?
        .ok_or_else(|| ApplicationError::NotFound(ticket_id))
}
