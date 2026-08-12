use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{MasterWork, WorkType};

/// Represents the physical edition of a publication (`Product`)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub slug: String,           // Deducted primary key
    pub master_id: Uuid,        // FK to MasterWork
    pub publisher_name: String,
    pub iso_code: String,
    pub year: u16,
    pub volume: Option<u32>,
    pub issue: Option<u32>,
    pub cover_type: Option<String>,
    pub isbn_13: Option<String>,
    pub cover_image_url: Option<String>,
    pub is_locked: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Represents a legacy slug redirection record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlugRedirect {
    pub old_slug: String,
    pub new_slug: String,
    pub created_at: DateTime<Utc>,
}

impl Product {
    /// Creates a new Product entity with deterministic Deducted Slug generation
    pub fn new(
        master: &MasterWork,
        publisher_name: String,
        iso_code: String,
        year: u16,
        volume: Option<u32>,
        issue: Option<u32>,
        cover_type: Option<String>,
        isbn_13: Option<String>,
        cover_image_url: Option<String>,
    ) -> Self {
        let slug = Self::generate_slug(
            master,
            &publisher_name,
            &iso_code,
            year,
            volume,
            issue,
            cover_type.as_deref(),
        );

        let now = Utc::now();
        Self {
            slug,
            master_id: master.id,
            publisher_name,
            iso_code,
            year,
            volume,
            issue,
            cover_type,
            isbn_13,
            cover_image_url,
            is_locked: false,
            created_at: now,
            updated_at: now,
        }
    }


    /// Generates canonical Deducted Slug based on WorkType rule specs
    pub fn generate_slug(
        master: &MasterWork,
        publisher_name: &str,
        iso_code: &str,
        year: u16,
        volume: Option<u32>,
        issue: Option<u32>,
        cover_type: Option<&str>,
    ) -> String {
        let raw_slug = match master.work_type {
            WorkType::MangaAs => {
                let vol_str = format!("{:02}", volume.unwrap_or(1));
                format!(
                    "{}-{}-{}-{}-{}",
                    iso_code, publisher_name, master.original_title, vol_str, year
                )
            }
            WorkType::ComicUs => {
                let iss_str = issue.unwrap_or(1).to_string();
                let cov_str = cover_type.unwrap_or("std");
                format!(
                    "{}-{}-{}-{}-{}-{}",
                    iso_code, publisher_name, master.original_title, iss_str, cov_str, year
                )
            }
            WorkType::Book => {
                format!("{}-{}-{}", iso_code, publisher_name, master.original_title)
            }
        };

        Self::sanitize_slug(&raw_slug)
    }

    /// Sanitizes string into canonical hyphenated lowercase slug
    pub fn sanitize_slug(input: &str) -> String {
        let lowered = input.to_lowercase();
        let mut result = String::with_capacity(lowered.len());
        let mut last_was_hyphen = false;

        for c in lowered.chars() {
            if c.is_alphanumeric() {
                result.push(c);
                last_was_hyphen = false;
            } else if (c == ' ' || c == '-' || c == '_') && !last_was_hyphen {
                if !result.is_empty() {
                    result.push('-');
                    last_was_hyphen = true;
                }
            }
        }

        result.trim_end_matches('-').to_string()
    }
}

impl SlugRedirect {
    pub fn new(old_slug: String, new_slug: String) -> Self {
        Self {
            old_slug,
            new_slug,
            created_at: Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_mock_master(title: &str, work_type: WorkType) -> MasterWork {
        MasterWork::new(title.to_string(), Uuid::now_v7(), work_type)
    }

    #[test]
    fn test_manga_deducted_slug() {
        let master = create_mock_master("Attack On Titan", WorkType::MangaAs);
        let product = Product::new(
            &master,
            "Planet Manga".to_string(),
            "it".to_string(),
            2012,
            Some(1),
            None,
            None,
            None,
            None,
        );
        assert_eq!(product.slug, "it-planet-manga-attack-on-titan-01-2012");
    }

    #[test]
    fn test_comic_deducted_slug() {
        let master = create_mock_master("Spider-Man", WorkType::ComicUs);
        let product = Product::new(
            &master,
            "Marvel".to_string(),
            "en".to_string(),
            2020,
            None,
            Some(1),
            Some("std".to_string()),
            Some("978-88-912-2736-4".to_string()),
            None,
        );
        assert_eq!(product.slug, "en-marvel-spider-man-1-std-2020");
    }

    #[test]
    fn test_book_deducted_slug() {
        let master = create_mock_master("Il Nome Della Rosa", WorkType::Book);
        let product = Product::new(
            &master,
            "Bompiani".to_string(),
            "it".to_string(),
            1980,
            None,
            None,
            None,
            None,
            None,
        );
        assert_eq!(product.slug, "it-bompiani-il-nome-della-rosa");
    }
}


