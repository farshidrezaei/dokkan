use crate::domain::error::ApplicationError;
use crate::domain::models::{
    PagedResult, RepairPartRecord, RepairSearchFilter, RepairStatus, RepairTicketRecord,
};
use crate::infrastructure::database::DatabaseHandle;
use rusqlite::{params, Connection, OptionalExtension};

pub(super) fn load_repair_parts(
    connection: &Connection,
    ticket_id: &str,
) -> Result<Vec<RepairPartRecord>, ApplicationError> {
    let mut statement = connection.prepare(
        "SELECT id, repair_ticket_id, product_id, product_name_snapshot, quantity,
                unit_purchase_price, unit_selling_price, created_at
         FROM repair_parts
         WHERE repair_ticket_id = ?1
         ORDER BY created_at ASC",
    )?;
    let rows = statement.query_map(params![ticket_id], |row| {
        Ok(RepairPartRecord {
            id: row.get(0)?,
            repair_ticket_id: row.get(1)?,
            product_id: row.get(2)?,
            product_name_snapshot: row.get(3)?,
            quantity: row.get(4)?,
            unit_purchase_price: row.get(5)?,
            unit_selling_price: row.get(6)?,
            created_at: row.get(7)?,
        })
    })?;
    let mut parts = Vec::new();
    for row_result in rows {
        parts.push(row_result?);
    }
    Ok(parts)
}

type RawRepairRow = (
    String,
    i64,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    Option<String>,
    String,
    i64,
    i64,
    i64,
    i64,
    String,
    Option<String>,
    Option<String>,
    String,
);

fn map_raw_repair_row(row: &rusqlite::Row<'_>) -> Result<RawRepairRow, rusqlite::Error> {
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
        row.get(12)?,
        row.get(13)?,
        row.get(14)?,
        row.get(15)?,
        row.get(16)?,
        row.get(17)?,
    ))
}

fn build_repair_ticket_record(
    connection: &Connection,
    raw: RawRepairRow,
) -> Result<RepairTicketRecord, ApplicationError> {
    let (
        id,
        ticket_number,
        customer_id,
        customer_name,
        customer_phone,
        device_name,
        device_serial,
        reported_issue,
        technician_notes,
        status_raw,
        estimated_cost,
        labor_fee,
        deposit_paid,
        settlement_paid_amount,
        received_at,
        completed_at,
        delivered_at,
        updated_at,
    ) = raw;
    let parts = load_repair_parts(connection, &id)?;
    let parts_total: i64 = parts
        .iter()
        .map(|part| (part.quantity * (part.unit_selling_price as f64)).round() as i64)
        .sum();
    Ok(RepairTicketRecord {
        id,
        ticket_number,
        customer_id,
        customer_name,
        customer_phone,
        device_name,
        device_serial,
        reported_issue,
        technician_notes,
        status: RepairStatus::parse_value(&status_raw).unwrap_or(RepairStatus::Received),
        estimated_cost,
        labor_fee,
        deposit_paid,
        settlement_paid_amount,
        parts_total,
        received_at,
        completed_at,
        delivered_at,
        updated_at,
        parts,
    })
}

pub fn get_repair_ticket_by_id(
    database_handle: &DatabaseHandle,
    ticket_id: &str,
) -> Result<Option<RepairTicketRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let raw_row = connection
            .query_row(
                "SELECT r.id, r.ticket_number, r.customer_id, c.full_name, c.phone_number,
                        r.device_name, r.device_serial, r.reported_issue, r.technician_notes,
                        r.status, r.estimated_cost, r.labor_fee, r.deposit_paid,
                        r.settlement_paid_amount, r.received_at, r.completed_at, r.delivered_at, r.updated_at
                 FROM repair_tickets r
                 INNER JOIN customers c ON c.id = r.customer_id
                 WHERE r.id = ?1",
                params![ticket_id],
                map_raw_repair_row,
            )
            .optional()?;

        match raw_row {
            Some(raw) => Ok(Some(build_repair_ticket_record(connection, raw)?)),
            None => Ok(None),
        }
    })
}

pub fn list_repair_tickets(
    database_handle: &DatabaseHandle,
    customer_id_filter: Option<&str>,
) -> Result<Vec<RepairTicketRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT r.id, r.ticket_number, r.customer_id, c.full_name, c.phone_number,
                    r.device_name, r.device_serial, r.reported_issue, r.technician_notes,
                    r.status, r.estimated_cost, r.labor_fee, r.deposit_paid,
                    r.settlement_paid_amount, r.received_at, r.completed_at, r.delivered_at, r.updated_at
             FROM repair_tickets r
             INNER JOIN customers c ON c.id = r.customer_id
             WHERE (?1 IS NULL OR r.customer_id = ?1)
             ORDER BY r.updated_at DESC",
        )?;

        let rows = statement.query_map(params![customer_id_filter], map_raw_repair_row)?;
        let mut raw_records = Vec::new();
        for row_result in rows {
            raw_records.push(row_result?);
        }
        drop(statement);

        let mut tickets = Vec::with_capacity(raw_records.len());
        for raw in raw_records {
            tickets.push(build_repair_ticket_record(connection, raw)?);
        }
        Ok(tickets)
    })
}

pub fn search_repair_tickets(
    database_handle: &DatabaseHandle,
    filter: &RepairSearchFilter,
) -> Result<PagedResult<RepairTicketRecord>, ApplicationError> {
    let query_pattern = filter
        .search_query
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"));
    let status_filter = filter.status.map(|status| status.as_str());
    let limit = filter.limit.clamp(1, 200) as i64;
    let offset = filter.offset as i64;

    let where_clause = "WHERE (?1 IS NULL OR r.status = ?1)
        AND (?2 IS NULL OR LOWER(r.device_name) LIKE LOWER(?2)
             OR LOWER(c.full_name) LIKE LOWER(?2)
             OR LOWER(c.phone_number) LIKE LOWER(?2)
             OR CAST(r.ticket_number AS TEXT) LIKE ?2)";

    database_handle.with_connection(|connection| {
        let count_sql = format!(
            "SELECT COUNT(*)
             FROM repair_tickets r
             INNER JOIN customers c ON c.id = r.customer_id
             {where_clause}"
        );
        let total_count: i64 =
            connection.query_row(&count_sql, params![status_filter, query_pattern], |row| {
                row.get(0)
            })?;

        let select_sql = format!(
            "SELECT r.id, r.ticket_number, r.customer_id, c.full_name, c.phone_number,
                    r.device_name, r.device_serial, r.reported_issue, r.technician_notes,
                    r.status, r.estimated_cost, r.labor_fee, r.deposit_paid,
                    r.settlement_paid_amount, r.received_at, r.completed_at, r.delivered_at, r.updated_at
             FROM repair_tickets r
             INNER JOIN customers c ON c.id = r.customer_id
             {where_clause}
             ORDER BY r.updated_at DESC
             LIMIT ?3 OFFSET ?4"
        );
        let mut statement = connection.prepare(&select_sql)?;
        let rows = statement.query_map(
            params![status_filter, query_pattern, limit, offset],
            map_raw_repair_row,
        )?;
        let mut raw_records = Vec::new();
        for row_result in rows {
            raw_records.push(row_result?);
        }
        drop(statement);

        let mut items = Vec::with_capacity(raw_records.len());
        for raw in raw_records {
            items.push(build_repair_ticket_record(connection, raw)?);
        }
        Ok(PagedResult {
            items,
            total_count: total_count.max(0) as usize,
        })
    })
}
