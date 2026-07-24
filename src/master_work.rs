use uuid::Uuid;

/// Definisce le categorie delle opere supportate dal nostro sistema
pub enum WorkType {
    Book,
    ComicUs,
    MangaAs,
}

/// Rappresenta l'astrazione pura di un'opera letteraria (Il Cuore del Catalogo)
pub struct MasterWork {
    pub id: Uuid,
    pub original_title: String,
    pub author_id: Uuid,
    pub work_type: WorkType,
}

// Il blocco 'impl' ci permette di definire metodi e costruttori per la nostra struct
impl MasterWork {
    /// Costruttore principale per creare una nuova MasterWork
    pub fn new(original_title: String, author_id: Uuid, work_type: WorkType) -> Self {
        Self {
            id: Uuid::now_v7(), // Genera automaticamente un UUID v7 basato sul tempo
            original_title,     // Shorthand syntax: equivale a original_title: original_title
            author_id,
            work_type,
        }
    }
}

// ... (codice precedente: enum WorkType, struct MasterWork, impl MasterWork)

#[cfg(test)]
mod tests {
    // Importa tutto ciò che è definito nel file principale (MasterWork, WorkType, ecc.)
    use super::*;

    #[test]
    fn test_masterwork_creation() {
        // 1. Arrange: Prepariamo i dati di input
        let expected_title = String::from("Berserk");
        let fake_author_id = Uuid::now_v7();

        // 2. Act: Eseguiamo l'azione da testare (istanziamo la struct)
        let master = MasterWork::new(expected_title, fake_author_id, WorkType::MangaAs);

        // 3. Assert: Verifichiamo che il risultato sia quello atteso
        assert_eq!(master.original_title, "Berserk");
        assert_eq!(master.author_id, fake_author_id);

        // Verifichiamo magicamente che l'ID generato sia un vero UUID v7!
        assert_eq!(master.id.get_version_num(), 7);
    }
}
