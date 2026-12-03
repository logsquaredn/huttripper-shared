use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgRow, Row};

#[derive(Debug, Serialize, Deserialize)]
pub struct HutsFilterResult {
    pub name: String,
    pub sanitized_name: String,
    pub state: String,
    pub sanitized_state: String,
    pub system: String,
    pub sanitized_system: String,
    pub max_capacity: i32,
    pub elevation: i32,
    pub elevation_gain: i32,
    pub mileage_one_way: String,
    pub dogs: bool,
    pub snow_machine: bool,
    pub sauna: bool,
    pub hot_tub: bool,
    pub ada_compliant: bool,
    pub point: Vec<f64>,
    pub image_links: Vec<String>
}

impl HutsFilterResult {

    pub fn map_from(row: PgRow) -> Result<Self, sqlx::Error> {
        let thumbnail_image: Option<String> = row.try_get("thumbnailimage")?;
        let image_links = if thumbnail_image.is_none() || thumbnail_image.clone().unwrap().is_empty() {
            vec![]
        } else {
            vec![thumbnail_image.unwrap()]
        };
        
        Ok(Self { 
            name: row.try_get("name")?, 
            sanitized_name: row.try_get("sanitizedname")?,
            state: row.try_get("state")?, 
            sanitized_state: row.try_get("sanitizedstate")?, 
            system: row.try_get("system")?, 
            sanitized_system: row.try_get("sanitizedsystem")?,
            max_capacity: row.try_get("maxcapacity")?,
            elevation: row.try_get("elevation")?,
            elevation_gain: row.try_get("elevationgain")?,
            mileage_one_way: row.try_get("mileageoneway")?,
            dogs: row.try_get("hasdogs")?,
            snow_machine: row.try_get("hassnowmachine")?,
            sauna: row.try_get("hassauna")?,
            hot_tub: row.try_get("hashottub")?,
            ada_compliant: row.try_get("hasadacompliant")?,
            point: vec![row.try_get("longitude")?, row.try_get("latitude")?],
            image_links: image_links
        })
    }
}