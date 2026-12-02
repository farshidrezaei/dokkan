use crate::domain::error::ApplicationError;
use crate::domain::validation::{validate_bulk_price_percentage, validate_non_negative_amount};
use serde::{Deserialize, Serialize};

const PERCENTAGE_DIVISOR: f64 = 100.0;
const ROUND_STEP_1000: i64 = 1_000;
const ROUND_STEP_5000: i64 = 5_000;
const ROUND_STEP_10000: i64 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriceRoundingStrategy {
    None,
    #[serde(rename = "nearest_1000")]
    Nearest1000,
    #[serde(rename = "nearest_5000")]
    Nearest5000,
    #[serde(rename = "nearest_10000")]
    Nearest10000,
}

pub fn calculate_adjusted_price(
    current_price: i64,
    percentage_change: f64,
    rounding_strategy: PriceRoundingStrategy,
) -> Result<i64, ApplicationError> {
    validate_non_negative_amount(current_price)?;
    validate_bulk_price_percentage(percentage_change)?;

    let factor = 1.0 + (percentage_change / PERCENTAGE_DIVISOR);
    let raw_adjusted = (current_price as f64) * factor;
    let rounded_integer = raw_adjusted.round() as i64;

    let step = match rounding_strategy {
        PriceRoundingStrategy::None => return Ok(rounded_integer.max(0)),
        PriceRoundingStrategy::Nearest1000 => ROUND_STEP_1000,
        PriceRoundingStrategy::Nearest5000 => ROUND_STEP_5000,
        PriceRoundingStrategy::Nearest10000 => ROUND_STEP_10000,
    };

    let half_step = step / 2;
    let snapped = ((rounded_integer + half_step) / step) * step;
    Ok(snapped.max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_driven_bulk_price_calculation() {
        let cases = [
            (100_000, 15.0, PriceRoundingStrategy::None, 115_000),
            (100_000, 12.5, PriceRoundingStrategy::Nearest1000, 113_000),
            (100_000, 12.0, PriceRoundingStrategy::Nearest5000, 110_000),
            (100_000, 14.0, PriceRoundingStrategy::Nearest5000, 115_000),
            (100_000, -10.0, PriceRoundingStrategy::Nearest10000, 90_000),
        ];

        for (current, percentage, strategy, expected) in cases {
            let result = calculate_adjusted_price(current, percentage, strategy);
            assert_eq!(result.ok(), Some(expected));
        }
    }

    #[test]
    fn table_driven_enum_wire_format_parity() {
        use crate::domain::models::PrintPaperProfile;

        let rounding_cases = [
            (PriceRoundingStrategy::None, "\"none\""),
            (PriceRoundingStrategy::Nearest1000, "\"nearest_1000\""),
            (PriceRoundingStrategy::Nearest5000, "\"nearest_5000\""),
            (PriceRoundingStrategy::Nearest10000, "\"nearest_10000\""),
        ];
        for (variant, expected_json) in rounding_cases {
            assert_eq!(serde_json::to_string(&variant).ok(), Some(expected_json.to_string()));
            assert_eq!(serde_json::from_str::<PriceRoundingStrategy>(expected_json).ok(), Some(variant));
        }

        let paper_cases = [
            (PrintPaperProfile::Thermal80mm, "\"thermal_80mm\""),
            (PrintPaperProfile::A5, "\"a5\""),
            (PrintPaperProfile::A4, "\"a4\""),
        ];
        for (variant, expected_json) in paper_cases {
            assert_eq!(serde_json::to_string(&variant).ok(), Some(expected_json.to_string()));
            assert_eq!(serde_json::from_str::<PrintPaperProfile>(expected_json).ok(), Some(variant));
        }
    }
}
