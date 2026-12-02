use crate::application::configuration_service;
use crate::domain::error::ApplicationErrorPayload;
use crate::domain::models::{
    BootstrapState, ChangePinInput, SetupShopInput, ShopConfiguration, UpdateShopConfigurationInput,
};
use crate::infrastructure::database::DatabaseHandle;
use tauri::State;

#[tauri::command]
pub fn get_bootstrap_state(
    database_state: State<'_, DatabaseHandle>,
) -> Result<BootstrapState, ApplicationErrorPayload> {
    configuration_service::get_bootstrap_state(&database_state)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn complete_initial_setup(
    database_state: State<'_, DatabaseHandle>,
    input: SetupShopInput,
) -> Result<ShopConfiguration, ApplicationErrorPayload> {
    configuration_service::complete_initial_setup(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn verify_owner_pin(
    database_state: State<'_, DatabaseHandle>,
    pin_code: String,
) -> Result<bool, ApplicationErrorPayload> {
    configuration_service::verify_owner_pin(&database_state, &pin_code)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn update_shop_configuration(
    database_state: State<'_, DatabaseHandle>,
    input: UpdateShopConfigurationInput,
) -> Result<ShopConfiguration, ApplicationErrorPayload> {
    configuration_service::update_shop_configuration(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn change_owner_pin(
    database_state: State<'_, DatabaseHandle>,
    input: ChangePinInput,
) -> Result<(), ApplicationErrorPayload> {
    configuration_service::change_owner_pin(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}
