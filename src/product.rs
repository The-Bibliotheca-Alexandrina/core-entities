use uuid::Uuid;

use crate::{MasterWork, WorkType};

/// Rappresenta l'edizione fisica di un'opera (Il Prodotto reale)
pub struct Product {
    pub slug: String,    // Chiave primaria dedotta
    pub master_id: Uuid, // Foreign key verso MasterWork
    pub publisher_name: String,
    pub isbn_13: Option<String>, // Usiamo Option perché potrebbe non avere l'ISBN
    pub is_locked: bool,
}

impl Product {
    /// Crea un nuovo Product generando automaticamente lo slug corretto
    pub fn new(
        master: &MasterWork, // Passiamo un riferimento (prestito) all'opera master
        publisher_name: String,
        iso_code: &str,
        year: u16,
        isbn_13: Option<String>,
    ) -> Self {
        // Il costrutto match ci obbliga a gestire TUTTI i casi possibili definiti nell'enum WorkType
        let generated_slug = match master.work_type {
            WorkType::MangaAs => {
                // Formato Manga: iso_code-publisher-title-year
                format!(
                    "{}-{}-{}-{}",
                    iso_code, publisher_name, master.original_title, year
                )
            }
            WorkType::ComicUs => {
                // Formato Comics (Semplificato)
                format!(
                    "{}-{}-{}-comic-{}",
                    iso_code, publisher_name, master.original_title, year
                )
            }
            WorkType::Book => {
                // Formato Libro standard
                format!("{}-{}-{}", iso_code, publisher_name, master.original_title)
            }
        };

        Self {
            // Applichiamo una normalizzazione base (lowercase e sostituzione spazi)
            slug: generated_slug.to_lowercase().replace(" ", "-"),
            master_id: master.id, // Copiamo l'ID generato nel master
            publisher_name,
            isbn_13,
            is_locked: false, // Di default i nuovi record non sono bloccati
        }
    }
}

#[cfg(test)]
mod tests {
    // Importiamo tutto dal modulo corrente (Product)
    use super::*;
    // Importiamo esplicitamente Uuid se non è già stato fatto a livello di file
    use uuid::Uuid;

    /// Helper function privata per i test: ci evita di ripetere la logica
    /// di creazione del MasterWork in ogni singolo caso di test.
    fn create_mock_master(title: &str, work_type: WorkType) -> MasterWork {
        MasterWork::new(title.to_string(), Uuid::now_v7(), work_type)
    }

    #[test]
    fn test_manga_slug_generation_and_normalization() {
        // 1. Arrange: Creiamo un MasterWork con spazi e maiuscole per testare la normalizzazione
        let master = create_mock_master("Attack On Titan", WorkType::MangaAs);

        // 2. Act: Passiamo la reference (&master)
        let product = Product::new(
            &master,
            "Planet Manga".to_string(), // Testiamo anche qui spazi e maiuscole
            "it",
            2012,
            None, // Testiamo l'assenza di ISBN
        );

        // 3. Assert
        // Verifica il formato Manga: iso_code-publisher-title-year
        assert_eq!(product.slug, "it-planet-manga-attack-on-titan-2012");
        assert!(!product.is_locked);
        assert_eq!(product.master_id, master.id);
        assert_eq!(product.isbn_13, None);
    }

    #[test]
    fn test_comic_slug_generation() {
        let master = create_mock_master("Spider Man", WorkType::ComicUs);

        let expected_isbn = "978-88-912-2736-4".to_string();

        let product = Product::new(
            &master,
            "Marvel".to_string(),
            "en",
            2020,
            Some(expected_isbn.clone()), // Usiamo clone() per non perdere l'ownership della variabile locale
        );

        // Verifica il formato Comic (semplificato): iso_code-publisher-title-comic-year
        assert_eq!(product.slug, "en-marvel-spider-man-comic-2020");
        // Verifica che l'Option<String> sia stata valorizzata correttamente
        assert_eq!(product.isbn_13, Some(expected_isbn));
    }

    #[test]
    fn test_book_slug_generation_ignores_year() {
        let master = create_mock_master("Il Nome Della Rosa", WorkType::Book);

        let product = Product::new(&master, "Bompiani".to_string(), "it", 1980, None);

        // Verifica il formato Book: iso_code-publisher-title (L'anno 1980 deve essere ignorato)
        assert_eq!(product.slug, "it-bompiani-il-nome-della-rosa");
    }
}
