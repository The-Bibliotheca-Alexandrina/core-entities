use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Organization domain entity representing an enterprise company or retail chain with legal invoicing metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Organization {
    pub id: Uuid,
    pub name: String,
    pub legal_code: String, // Tax Code / VAT / P.IVA
    pub pec_email: Option<String>,
    pub sdi_code: Option<String>, // SDI Recipient Code for Italian Electronic Invoicing
    pub billing_address: Option<String>,
    pub billing_city: Option<String>,
    pub billing_postal_code: Option<String>,
    pub billing_country: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Organization {
    pub fn new(
        name: String,
        legal_code: String,
        pec_email: Option<String>,
        sdi_code: Option<String>,
        billing_address: Option<String>,
        billing_city: Option<String>,
        billing_postal_code: Option<String>,
        billing_country: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            name,
            legal_code,
            pec_email,
            sdi_code,
            billing_address,
            billing_city,
            billing_postal_code,
            billing_country: billing_country.or_else(|| Some("IT".to_string())),
            created_at: now,
            updated_at: now,
        }
    }
}

/// Store/Location domain entity representing a physical store location with structured address and Google Maps integration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Store {
    pub id: Uuid,
    pub org_id: Uuid,
    pub name: String,
    pub street_address: String,
    pub city: String,
    pub postal_code: String,
    pub province_state: String,
    pub country_code: String,
    pub google_place_id: Option<String>,
    pub google_maps_url: String,
    pub latitude: f64,
    pub longitude: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Store {
    pub fn new(
        org_id: Uuid,
        name: String,
        street_address: String,
        city: String,
        postal_code: String,
        province_state: String,
        country_code: Option<String>,
        google_place_id: Option<String>,
        latitude: f64,
        longitude: f64,
    ) -> Self {
        let country = country_code.unwrap_or_else(|| "IT".to_string());
        let full_addr_query = format!("{}, {} {}, {}", street_address, postal_code, city, country);
        let google_maps_url = format!(
            "https://www.google.com/maps/search/?api=1&query={}",
            urlencoding::encode(&full_addr_query)
        );

        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            org_id,
            name,
            street_address,
            city,
            postal_code,
            province_state,
            country_code: country,
            google_place_id,
            google_maps_url,
            latitude,
            longitude,
            created_at: now,
            updated_at: now,
        }
    }
}

/// StockItem domain entity representing inventory stock for a product slug at a store location
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockItem {
    pub id: Uuid,
    pub store_id: Uuid,
    pub product_slug: String,
    pub quantity: i32,
    pub reserved_quantity: i32,
    pub cached_display_data: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl StockItem {
    pub fn new(
        store_id: Uuid,
        product_slug: String,
        quantity: i32,
        cached_display_data: Option<serde_json::Value>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            store_id,
            product_slug,
            quantity,
            reserved_quantity: 0,
            cached_display_data,
            created_at: now,
            updated_at: now,
        }
    }
}

/// LoyaltyCard domain entity representing a digital membership card issued by an organization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoyaltyCard {
    pub id: Uuid,
    pub org_id: Uuid,
    pub account_id: Uuid,
    pub card_number: String,
    pub points_balance: i32,
    pub tier: String,
    pub rule_config: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl LoyaltyCard {
    pub fn new(
        org_id: Uuid,
        account_id: Uuid,
        card_number: String,
        tier: String,
        rule_config: Option<serde_json::Value>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            org_id,
            account_id,
            card_number,
            points_balance: 0,
            tier,
            rule_config,
            created_at: now,
            updated_at: now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_organization_and_store_creation_with_address() {
        let org = Organization::new(
            "Fumetterie Italia".to_string(),
            "IT12345678901".to_string(),
            Some("fumetterie@pec.it".to_string()),
            Some("M5UXCR1".to_string()),
            Some("Via Torino 15".to_string()),
            Some("Milano".to_string()),
            Some("20123".to_string()),
            Some("IT".to_string()),
        );
        assert_eq!(org.id.get_version_num(), 7);
        assert_eq!(org.sdi_code, Some("M5UXCR1".to_string()));

        let store = Store::new(
            org.id,
            "Sede Roma Centro".to_string(),
            "Via del Corso 100".to_string(),
            "Roma".to_string(),
            "00186".to_string(),
            "RM".to_string(),
            Some("IT".to_string()),
            Some("ChIJgTwBwseaJxARJLrR_v4_3gM".to_string()),
            41.9028,
            12.4964,
        );
        assert_eq!(store.org_id, org.id);
        assert!(store.google_maps_url.contains("google.com/maps"));
    }
}

