use std::path::PathBuf;

pub const DEFAULT_DATABASE_FILE_NAME: &str = "dokkan.sqlite";
pub const DEFAULT_BACKUP_FOLDER_NAME: &str = "backups";
pub const DEFAULT_BACKUP_RETENTION_WEEKS: usize = 8;

#[derive(Debug, Clone)]
pub struct ApplicationPaths {
    pub database_file_path: PathBuf,
    pub default_backup_directory: PathBuf,
}

impl ApplicationPaths {
    pub fn from_data_directory(data_directory: PathBuf) -> Self {
        let database_file_path = data_directory.join(DEFAULT_DATABASE_FILE_NAME);
        let default_backup_directory = data_directory.join(DEFAULT_BACKUP_FOLDER_NAME);
        Self {
            database_file_path,
            default_backup_directory,
        }
    }
}
