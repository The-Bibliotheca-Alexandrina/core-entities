use std::fmt;

/// Modella tutti i possibili stati di fallimento del nostro Dominio
#[derive(Debug, PartialEq)]
pub enum DomainError {
    RecordNotFound(String),
    InvalidSlug(String),
    DatabaseConnectionFailed,
}

// Implementiamo il trait Display (equivalente in parte al toString() di Java/C#)
impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Usiamo il pattern matching per estrarre il contesto specifico di ogni errore
        match self {
            DomainError::RecordNotFound(id) => write!(f, "Record non trovato. Identificativo: {}", id),
            DomainError::InvalidSlug(slug) => write!(f, "Il formato dello slug non è valido: {}", slug),
            DomainError::DatabaseConnectionFailed => write!(f, "Errore critico di comunicazione con il database"),
        }
    }
}

// Opzionale ma raccomandato: diciamo a Rust che questa Enum è ufficialmente un "Errore"
impl std::error::Error for DomainError {}