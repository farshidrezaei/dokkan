use crate::application::repair_service;
use crate::domain::error::ApplicationErrorPayload;
use crate::domain::models::{
    PagedResult, RepairPartInput, RepairSearchFilter, RepairSettlementInput, RepairStatus,
    RepairTicketInput, RepairTicketRecord,
};
use crate::infrastructure::database::DatabaseHandle;
use tauri::State;

#[tauri::command]
pub fn list_repair_tickets(
    database_state: State<'_, DatabaseHandle>,
) -> Result<Vec<RepairTicketRecord>, ApplicationErrorPayload> {
    repair_service::list_repair_tickets(&database_state).map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn search_repair_tickets(
    database_state: State<'_, DatabaseHandle>,
    filter: RepairSearchFilter,
) -> Result<PagedResult<RepairTicketRecord>, ApplicationErrorPayload> {
    repair_service::search_repair_tickets(&database_state, filter)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn save_repair_ticket(
    database_state: State<'_, DatabaseHandle>,
    input: RepairTicketInput,
) -> Result<RepairTicketRecord, ApplicationErrorPayload> {
    repair_service::save_repair_ticket(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn update_repair_status(
    database_state: State<'_, DatabaseHandle>,
    ticket_id: String,
    next_status: RepairStatus,
) -> Result<RepairTicketRecord, ApplicationErrorPayload> {
    repair_service::update_repair_status(&database_state, &ticket_id, next_status)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn complete_repair_delivery(
    database_state: State<'_, DatabaseHandle>,
    input: RepairSettlementInput,
) -> Result<RepairTicketRecord, ApplicationErrorPayload> {
    repair_service::complete_repair_delivery(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn attach_repair_part(
    database_state: State<'_, DatabaseHandle>,
    input: RepairPartInput,
) -> Result<RepairTicketRecord, ApplicationErrorPayload> {
    repair_service::attach_repair_part(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn remove_repair_part(
    database_state: State<'_, DatabaseHandle>,
    part_id: String,
) -> Result<RepairTicketRecord, ApplicationErrorPayload> {
    repair_service::remove_repair_part(&database_state, &part_id)
        .map_err(ApplicationErrorPayload::from)
}
