//! Pure-Rust campus directory and listing metadata for IQ City Complex.

pub const NAME: &str = "IQ City Complex";
pub const CATEGORY: &str = "Apartment complex";
pub const ADDRESS: &str = "H89M+9J7, Durgapur, West Bengal 713205";
pub const PLUS_CODE: &str = "H89M+9J7";
pub const RATING: &str = "5.0";

#[derive(Debug, Clone, PartialEq)]
pub struct CampusPlace {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
    pub url: &'static str,
}

pub const PLACES: &[CampusPlace] = &[
    CampusPlace {
        id: 1,
        name: "Myrtle Dell Tower 7 (MD 7)",
        category: "Residential & Sports",
        note: "Residential apartment tower inside IQ City on MD Block Rd.",
        url: "https://cyberia-org.github.io/md7-iq-city/",
    },
    CampusPlace {
        id: 2,
        name: "IQ City Badminton Court",
        category: "Residential & Sports",
        note: "Badminton court at Kids Play Area with live 21-point scoreboard.",
        url: "https://cyberia-org.github.io/iq-city-badminton-court/",
    },
    CampusPlace {
        id: 3,
        name: "IQ City Facility Office",
        category: "Services",
        note: "Facility management office and resident helpdesk.",
        url: "https://cyberia-org.github.io/iq-city-facility-office/",
    },
    CampusPlace {
        id: 4,
        name: "Studio KSHITIJ",
        category: "Services",
        note: "Creative studio at Myrtle Croft 2, IQ City MC2.",
        url: "https://cyberia-org.github.io/studio-kshitij/",
    },
    CampusPlace {
        id: 5,
        name: "Tinku Ambulance Service",
        category: "Services",
        note: "24-hour ambulance service on MD Block Rd.",
        url: "https://cyberia-org.github.io/tinku-ambulance/",
    },
    CampusPlace {
        id: 6,
        name: "Friedwala Durgapur",
        category: "Dining",
        note: "Fast food restaurant at Stall No.17, Ariyan Adda, IQ City.",
        url: "https://cyberia-org.github.io/friedwala-durgapur/",
    },
    CampusPlace {
        id: 7,
        name: "11:11 BISTRO",
        category: "Dining",
        note: "Bistro & cafe at Shop No. 9, Mohunbagan Ave near IQ City.",
        url: "https://cyberia-org.github.io/11-11-bistro/",
    },
    CampusPlace {
        id: 8,
        name: "Saffron Grill",
        category: "Dining",
        note: "Multicuisine Mughlai restaurant on Mohunbagan Ave, B-Zone.",
        url: "https://cyberia-org.github.io/saffron-grill/",
    },
    CampusPlace {
        id: 9,
        name: "Health In A Cup",
        category: "Dining",
        note: "Juice shop on Mohunbagan Ave, B-Zone, Durgapur.",
        url: "https://cyberia-org.github.io/health-in-a-cup/",
    },
];

/// Places filtered by category; "All" (or empty) returns everything.
pub fn by_category(category: &str) -> Vec<&'static CampusPlace> {
    PLACES
        .iter()
        .filter(|p| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || p.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

pub fn place_count() -> usize {
    PLACES.len()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON array of campus places for a category.
pub fn places_json(category: &str) -> String {
    let rows: Vec<String> = by_category(category)
        .iter()
        .map(|p| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\",\"url\":\"{}\"}}",
                p.id,
                esc(p.name),
                esc(p.category),
                esc(p.note),
                esc(p.url)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_all_places() {
        assert_eq!(by_category("All").len(), PLACES.len());
        assert_eq!(by_category("").len(), PLACES.len());
        assert_eq!(place_count(), 9);
    }

    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(by_category("dining").len(), 4);
        assert_eq!(by_category("SERVICES").len(), 3);
        assert_eq!(by_category("Residential & Sports").len(), 2);
        assert!(by_category("unknown").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for p in PLACES {
            assert_eq!(PLACES.iter().filter(|q| q.id == p.id).count(), 1);
        }
    }

    #[test]
    fn json_shape_and_urls() {
        let j = places_json("Residential & Sports");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("https://cyberia-org.github.io/md7-iq-city/"));
        assert!(j.contains("https://cyberia-org.github.io/iq-city-badminton-court/"));
        assert_eq!(places_json("none"), "[]");
    }

    #[test]
    fn all_urls_use_https() {
        for p in PLACES {
            assert!(p.url.starts_with("https://cyberia-org.github.io/"));
        }
    }

    #[test]
    fn listing_details_from_maps() {
        assert_eq!(NAME, "IQ City Complex");
        assert_eq!(CATEGORY, "Apartment complex");
        assert_eq!(RATING, "5.0");
        assert!(ADDRESS.contains("H89M+9J7") && ADDRESS.contains("713205"));
    }
}
