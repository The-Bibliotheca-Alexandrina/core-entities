use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Supported work categories in the AUC platform
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkType {
    Book,
    ComicUs,
    MangaAs,
}

impl WorkType {
    pub fn as_str(&self) -> &'static str {
        match self {
            WorkType::Book => "Book",
            WorkType::ComicUs => "ComicUs",
            WorkType::MangaAs => "MangaAs",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Book" => Some(WorkType::Book),
            "ComicUs" => Some(WorkType::ComicUs),
            "MangaAs" => Some(WorkType::MangaAs),
            _ => None,
        }
    }
}

/// Abstract representation of a literary/artistic work (`MasterWork`)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterWork {
    pub id: Uuid,
    pub original_title: String,
    pub author_id: Uuid,
    pub work_type: WorkType,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl MasterWork {
    /// Creates a new MasterWork domain entity with UUID v7
    pub fn new(original_title: String, author_id: Uuid, work_type: WorkType) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            original_title,
            author_id,
            work_type,
            created_at: now,
            updated_at: now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_masterwork_creation() {
        let expected_title = String::from("Berserk");
        let fake_author_id = Uuid::now_v7();

        let master = MasterWork::new(expected_title, fake_author_id, WorkType::MangaAs);

        assert_eq!(master.original_title, "Berserk");
        assert_eq!(master.author_id, fake_author_id);
        assert_eq!(master.id.get_version_num(), 7);
        assert_eq!(master.work_type.as_str(), "MangaAs");
    }
}

