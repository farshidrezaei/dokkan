use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurrencyUnit {
    Toman,
    Rial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Light,
    Dark,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrintPaperProfile {
    #[serde(rename = "thermal_80mm")]
    Thermal80mm,
    A5,
    A4,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeColorTokens {
    pub background: String,
    pub surface: String,
    pub surface_elevated: String,
    pub border: String,
    pub foreground: String,
    pub muted: String,
    pub primary: String,
    pub primary_foreground: String,
    pub accent: String,
}

pub const DEFAULT_AUTO_LOCK_MINUTES: usize = 15;

fn default_auto_lock_minutes() -> usize {
    DEFAULT_AUTO_LOCK_MINUTES
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShopConfiguration {
    pub shop_name: String,
    pub phone_number: String,
    pub address: String,
    pub currency_unit: CurrencyUnit,
    pub has_repairs_module: bool,
    pub stale_price_threshold_days: i64,
    pub print_paper_profile: PrintPaperProfile,
    pub backup_directory_path: String,
    pub backup_retention_weeks: usize,
    pub theme_mode: ThemeMode,
    pub custom_theme_tokens: Option<ThemeColorTokens>,
    #[serde(default = "default_auto_lock_minutes")]
    pub auto_lock_minutes: usize,
    pub is_initialized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapState {
    pub configuration: ShopConfiguration,
    pub is_locked: bool,
    pub has_weekly_backup: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupShopInput {
    pub shop_name: String,
    pub phone_number: String,
    pub address: String,
    pub currency_unit: CurrencyUnit,
    pub has_repairs_module: bool,
    pub print_paper_profile: PrintPaperProfile,
    pub backup_directory_path: String,
    pub owner_pin: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShopConfigurationInput {
    pub shop_name: String,
    pub phone_number: String,
    pub address: String,
    pub currency_unit: CurrencyUnit,
    pub has_repairs_module: bool,
    pub stale_price_threshold_days: i64,
    pub print_paper_profile: PrintPaperProfile,
    pub backup_directory_path: String,
    pub backup_retention_weeks: usize,
    pub theme_mode: ThemeMode,
    pub custom_theme_tokens: Option<ThemeColorTokens>,
    #[serde(default = "default_auto_lock_minutes")]
    pub auto_lock_minutes: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePinInput {
    pub current_pin: String,
    pub new_pin: String,
}
