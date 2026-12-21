pub const SCHOOL_NAME: &str = "Bijra High School";
pub const CATEGORY: &str = "High school";
pub const ADDRESS: &str = "H8JW+GX4, Bijra Mahali Para Rd, near IQ City Hospital, Corporation No 2, Durgapur Municipal, Bijra, West Bengal 713205";
pub const PLUS_CODE: &str = "H8JW+GX4";
pub const HOURS: &str = "10:30 AM – 4 PM";
pub const MAPS_URL: &str = "https://maps.app.goo.gl/tuYrSRyHYoajpRE79";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampusProgram {
    pub id: u8,
    pub category: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub summary: &'static str,
}

pub const CATEGORIES: &[&str] = &[
    "All",
    "Academics & Streams",
    "Campus & Labs",
    "Admissions & Office",
    "Student Life",
];

pub const PROGRAMS: &[CampusProgram] = &[
    CampusProgram {
        id: 1,
        category: "Academics & Streams",
        title: "Secondary Curriculum (Classes V–X)",
        detail: "WBBSE Board Alignment · Bengali & English",
        summary: "Core foundation in mathematics, physical sciences, life sciences, languages, and social studies.",
    },
    CampusProgram {
        id: 2,
        category: "Academics & Streams",
        title: "Higher Secondary Streams (XI–XII)",
        detail: "WBCHSE · Science, Arts & Commerce",
        summary: "Structured senior secondary subject combinations preparing students for board and entrance exams.",
    },
    CampusProgram {
        id: 3,
        category: "Campus & Labs",
        title: "Prafulla Chandra Science Lab",
        detail: "Physics, Chemistry & Biology Practicals",
        summary: "Dedicated laboratory wing on campus supporting hands-on experiments and board practical assessments.",
    },
    CampusProgram {
        id: 4,
        category: "Campus & Labs",
        title: "School Library & Reading Corner",
        detail: "Reference Books · Exam Guides",
        summary: "Quiet academic reading space stocked with textbooks, reference volumes, and past question papers.",
    },
    CampusProgram {
        id: 5,
        category: "Admissions & Office",
        title: "Office & Visiting Hours (10:30 AM–4 PM)",
        detail: "Near IQ City Hospital · Bijra Mahali Para Rd",
        summary: "In-person enquiries, transfer certificates, and academic record verification during school hours.",
    },
    CampusProgram {
        id: 6,
        category: "Admissions & Office",
        title: "Admission & Document Checklist",
        detail: "Birth Certificate · Previous Marksheet",
        summary: "Prepare Aadhaar copy, transfer certificate, and passport photographs before visiting the school office.",
    },
    CampusProgram {
        id: 7,
        category: "Student Life",
        title: "Campus Assembly & Heritage (Estd. 1974)",
        detail: "50+ Years · Bijra Community",
        summary: "Morning assembly, cultural observances, and community education rooted in Bijra since 1974.",
    },
    CampusProgram {
        id: 8,
        category: "Student Life",
        title: "Sports Ground & Co-Curriculars",
        detail: "Athletics · Annual Sports · Quiz",
        summary: "Open campus courtyard and annual inter-house sports, science exhibitions, and debate activities.",
    },
];

fn escape_json(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

pub fn filter_programs(category: &str, query: &str) -> Vec<&'static CampusProgram> {
    let cat_norm = category.trim().to_ascii_lowercase();
    let q_norm = query.trim().to_ascii_lowercase();
    PROGRAMS
        .iter()
        .filter(|p| {
            cat_norm.is_empty() || cat_norm == "all" || p.category.to_ascii_lowercase() == cat_norm
        })
        .filter(|p| {
            q_norm.is_empty()
                || p.title.to_ascii_lowercase().contains(&q_norm)
                || p.detail.to_ascii_lowercase().contains(&q_norm)
                || p.summary.to_ascii_lowercase().contains(&q_norm)
                || p.category.to_ascii_lowercase().contains(&q_norm)
        })
        .collect()
}

pub fn programs_json(category: &str, query: &str) -> String {
    let items = filter_programs(category, query);
    let mut json = String::from("[");
    for (idx, p) in items.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            "{{\"id\":{},\"category\":\"{}\",\"title\":\"{}\",\"detail\":\"{}\",\"summary\":\"{}\"}}",
            p.id,
            escape_json(p.category),
            escape_json(p.title),
            escape_json(p.detail),
            escape_json(p.summary)
        ));
    }
    json.push(']');
    json
}

pub fn checklist_summary_json(ids_csv: &str) -> String {
    let mut unique_ids: Vec<u8> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u8>() {
            if PROGRAMS.iter().any(|p| p.id == id) && !unique_ids.contains(&id) {
                unique_ids.push(id);
            }
        }
    }
    let titles: Vec<String> = unique_ids
        .iter()
        .filter_map(|id| PROGRAMS.iter().find(|p| p.id == *id))
        .map(|p| format!("\"{}\"", escape_json(p.title)))
        .collect();
    format!(
        "{{\"count\":{},\"items\":[{}]}}",
        unique_ids.len(),
        titles.join(",")
    )
}

pub fn categories_json() -> String {
    let items: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", escape_json(c)))
        .collect();
    format!("[{}]", items.join(","))
}

pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=359 => "xs",
        360..=639 => "mobile",
        640..=1023 => "tablet",
        1024..=1919 => "desktop",
        _ => "ultrawide",
    }
}

pub fn listing_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"category\":\"{}\",\"address\":\"{}\",\"plusCode\":\"{}\",\"hours\":\"{}\",\"mapsUrl\":\"{}\"}}",
        escape_json(SCHOOL_NAME),
        escape_json(CATEGORY),
        escape_json(ADDRESS),
        escape_json(PLUS_CODE),
        escape_json(HOURS),
        escape_json(MAPS_URL),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_metadata_matches_verified_maps_data() {
        assert_eq!(SCHOOL_NAME, "Bijra High School");
        assert_eq!(CATEGORY, "High school");
        assert!(ADDRESS.contains("Bijra Mahali Para Rd"));
        assert_eq!(PLUS_CODE, "H8JW+GX4");
        assert_eq!(HOURS, "10:30 AM – 4 PM");
        assert_eq!(MAPS_URL, "https://maps.app.goo.gl/tuYrSRyHYoajpRE79");
    }

    #[test]
    fn category_filter_returns_expected_counts() {
        assert_eq!(filter_programs("All", "").len(), 8);
        assert_eq!(filter_programs("Academics & Streams", "").len(), 2);
        assert_eq!(filter_programs("Campus & Labs", "").len(), 2);
        assert_eq!(filter_programs("Admissions & Office", "").len(), 2);
        assert_eq!(filter_programs("Student Life", "").len(), 2);
    }

    #[test]
    fn search_filter_matches_case_insensitively() {
        let lab = filter_programs("All", "science lab");
        assert_eq!(lab.len(), 1);
        assert_eq!(lab[0].id, 3);

        let hours = filter_programs("Admissions & Office", "10:30");
        assert_eq!(hours.len(), 1);
        assert_eq!(hours[0].id, 5);
    }

    #[test]
    fn checklist_summary_deduplicates_and_ignores_invalid_ids() {
        let summary = checklist_summary_json("1, 3, 1, 99, xyz, 7");
        assert!(summary.contains("\"count\":3"));
        assert!(summary.contains("Secondary Curriculum"));
        assert!(summary.contains("Prafulla Chandra Science Lab"));
        assert!(summary.contains("Campus Assembly & Heritage"));
    }

    #[test]
    fn json_outputs_have_expected_shapes() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.ends_with(']'));
        assert!(cats.contains("\"Campus & Labs\""));

        let meta = listing_meta_json();
        assert!(meta.starts_with('{') && meta.ends_with('}'));
        assert!(meta.contains("\"plusCode\":\"H8JW+GX4\""));
    }

    #[test]
    fn viewport_tiers_cover_all_breakpoints() {
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }
}
