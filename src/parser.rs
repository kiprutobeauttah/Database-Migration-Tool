// Parser module for migration file parsing

use std::fs;
use std::path::{Path, PathBuf};
use crate::errors::{MigratorError, Result};

/// Represents a parsed migration
#[derive(Debug, Clone)]
pub struct Migration {
    pub version: String,
    pub name: String,
    pub up_sql: String,
    pub down_sql: String,
}

/// Represents a migration file
#[derive(Debug, Clone)]
pub struct MigrationFile {
    pub path: PathBuf,
    pub version: String,
}

/// Parser for migration files
pub struct MigrationParser {
    migrations_dir: PathBuf,
}

impl MigrationParser {
    pub fn new(migrations_dir: PathBuf) -> Self {
        Self { migrations_dir }
    }

    /// Parse a migration file
    pub fn parse_file(&self, path: &Path) -> Result<Migration> {
        let content = fs::read_to_string(path)
            .map_err(|e| MigratorError::FileNotFound(format!("{}: {}", path.display(), e)))?;

        let version = self.extract_version(path)?;
        let name = self.extract_name(path)?;

        // Split on delimiters
        let up_marker = "-- migrator:up";
        let down_marker = "-- migrator:down";

        let up_sql = if let Some(up_start) = content.find(up_marker) {
            let up_content = &content[up_start + up_marker.len()..];
            if let Some(down_start) = up_content.find(down_marker) {
                up_content[..down_start].trim().to_string()
            } else {
                up_content.trim().to_string()
            }
        } else {
            return Err(MigratorError::ParseError(format!(
                "Missing '{}' marker in {}",
                up_marker,
                path.display()
            ))
            .into());
        };

        let down_sql = if let Some(down_start) = content.find(down_marker) {
            content[down_start + down_marker.len()..].trim().to_string()
        } else {
            return Err(MigratorError::ParseError(format!(
                "Missing '{}' marker in {}",
                down_marker,
                path.display()
            ))
            .into());
        };

        Ok(Migration {
            version,
            name,
            up_sql,
            down_sql,
        })
    }

    /// Extract version from filename (YYYYMMDD_HHMMSS format)
    fn extract_version(&self, path: &Path) -> Result<String> {
        let filename = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| MigratorError::ParseError(format!("Invalid filename: {}", path.display())))?;

        // Extract timestamp part (first 15 characters: YYYYMMDD_HHMMSS)
        if filename.len() >= 15 {
            Ok(filename[..15].to_string())
        } else {
            Err(MigratorError::ParseError(format!(
                "Invalid migration filename format: {}",
                filename
            ))
            .into())
        }
    }

    /// Extract name from filename
    fn extract_name(&self, path: &Path) -> Result<String> {
        let filename = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| MigratorError::ParseError(format!("Invalid filename: {}", path.display())))?;

        // Extract name part (after timestamp and underscore)
        if filename.len() > 16 {
            Ok(filename[16..].to_string())
        } else {
            Err(MigratorError::ParseError(format!(
                "Invalid migration filename format: {}",
                filename
            ))
            .into())
        }
    }

    /// Scan migrations directory and return sorted list of migration files
    pub fn scan_directory(&self) -> Result<Vec<MigrationFile>> {
        if !self.migrations_dir.exists() {
            return Ok(Vec::new());
        }

        let mut files = Vec::new();

        for entry in fs::read_dir(&self.migrations_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("sql") {
                let version = self.extract_version(&path)?;
                files.push(MigrationFile { path, version });
            }
        }

        // Sort by version (timestamp)
        files.sort_by(|a, b| a.version.cmp(&b.version));

        Ok(files)
    }
}

