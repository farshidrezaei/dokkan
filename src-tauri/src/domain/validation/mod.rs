pub mod common;
pub mod domain_inputs;

pub use common::*;
pub use domain_inputs::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_driven_pin_validation() {
        let cases = [
            ("1234", true),
            ("12345678", true),
            ("123", false),
            ("123456789", false),
            ("12ab", false),
            ("12\x003", false),
        ];

        for (input, should_pass) in cases {
            assert_eq!(
                validate_pin_code(input).is_ok(),
                should_pass,
                "PIN case failed for {input:?}"
            );
        }
    }

    #[test]
    fn table_driven_safe_backup_path_validation() {
        let cases = [
            ("/mnt/usb/dokkan-backups", true),
            ("D:\\DokkanBackups", true),
            ("", false),
            ("/mnt/usb/../etc/passwd", false),
            ("/tmp/bad\0path", false),
        ];

        for (input, should_pass) in cases {
            assert_eq!(
                validate_safe_backup_path(input).is_ok(),
                should_pass,
                "Backup path case failed for {input:?}"
            );
        }
    }

    #[test]
    fn table_driven_hex_color_validation() {
        let cases = [
            ("#0F766E", true),
            ("#ffffff", true),
            ("#FFF", false),
            ("0F766E", false),
            ("#GGGGGG", false),
        ];

        for (input, should_pass) in cases {
            assert_eq!(validate_hex_color(input).is_ok(), should_pass);
        }
    }
}
