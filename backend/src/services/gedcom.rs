use std::collections::HashMap;

use chrono::{Datelike, NaiveDate};
use uuid::Uuid;

use crate::models::{
    people::{DatePrecision, Person},
    unions::{UnionChildRecord, UnionRecord, UnionType},
};

#[derive(Debug, Clone)]
pub struct ParsedGedcomPerson {
    pub xref: String,
    pub first_name: String,
    pub last_name: Option<String>,
    pub gender: Option<String>,
    pub birth_date: Option<NaiveDate>,
    pub birth_date_precision: DatePrecision,
    pub death_date: Option<NaiveDate>,
    pub death_date_precision: DatePrecision,
    pub is_living: bool,
    pub occupation: Option<String>,
    pub bio: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ParsedGedcomFamily {
    pub xref: String,
    pub partner_a_xref: Option<String>,
    pub partner_b_xref: Option<String>,
    pub union_type: UnionType,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub child_xrefs: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ParsedGedcom {
    pub people: Vec<ParsedGedcomPerson>,
    pub families: Vec<ParsedGedcomFamily>,
}

const GEDCOM_MONTHS: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];

/// Serializes family tree data to standard GEDCOM 5.5.1 format.
pub fn export_gedcom(
    people: &[Person],
    unions: &[UnionRecord],
    union_children: &[UnionChildRecord],
) -> String {
    let mut out = String::new();
    out.push_str("0 HEAD\n");
    out.push_str("1 SOUR MY_TIES\n");
    out.push_str("2 NAME My Ties\n");
    out.push_str("1 GEDC\n");
    out.push_str("2 VERS 5.5.1\n");
    out.push_str("2 FORM LINEAGE-LINKED\n");
    out.push_str("1 CHAR UTF-8\n");

    let mut person_xref: HashMap<Uuid, String> = HashMap::new();
    for (idx, p) in people.iter().enumerate() {
        person_xref.insert(p.id, format!("@I{}@", idx + 1));
    }

    let mut union_xref: HashMap<Uuid, String> = HashMap::new();
    for (idx, u) in unions.iter().enumerate() {
        union_xref.insert(u.id, format!("@F{}@", idx + 1));
    }

    let mut fams_by_person: HashMap<Uuid, Vec<String>> = HashMap::new();
    for u in unions {
        if let Some(fx) = union_xref.get(&u.id) {
            fams_by_person
                .entry(u.partner_a_id)
                .or_default()
                .push(fx.clone());
            if let Some(pb) = u.partner_b_id {
                fams_by_person.entry(pb).or_default().push(fx.clone());
            }
        }
    }

    let mut famc_by_person: HashMap<Uuid, Vec<String>> = HashMap::new();
    let mut children_by_union: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for uc in union_children {
        if let Some(fx) = union_xref.get(&uc.union_id) {
            famc_by_person
                .entry(uc.child_id)
                .or_default()
                .push(fx.clone());
        }
        children_by_union
            .entry(uc.union_id)
            .or_default()
            .push(uc.child_id);
    }

    for p in people {
        let Some(ix) = person_xref.get(&p.id) else {
            continue;
        };
        out.push_str(&format!("0 {ix} INDI\n"));
        let surname = p.last_name.as_deref().unwrap_or("");
        out.push_str(&format!(
            "1 NAME {} /{}/\n",
            sanitize_line(&p.first_name),
            sanitize_line(surname)
        ));
        if let Some(sex) = gender_to_gedcom(p.gender.as_deref()) {
            out.push_str(&format!("1 SEX {sex}\n"));
        }
        if let Some(bdate) = p.birth_date {
            out.push_str("1 BIRT\n");
            out.push_str(&format!(
                "2 DATE {}\n",
                format_gedcom_date(bdate, p.birth_date_precision)
            ));
        }
        if !p.is_living || p.death_date.is_some() {
            out.push_str("1 DEAT");
            if p.death_date.is_none() {
                out.push_str(" Y\n");
            } else {
                out.push('\n');
                if let Some(ddate) = p.death_date {
                    out.push_str(&format!(
                        "2 DATE {}\n",
                        format_gedcom_date(ddate, p.death_date_precision)
                    ));
                }
            }
        }
        if let Some(ref occu) = p.occupation {
            out.push_str(&format!("1 OCCU {}\n", sanitize_line(occu)));
        }
        if let Some(ref bio) = p.bio {
            out.push_str(&format!("1 NOTE {}\n", sanitize_line(bio)));
        }
        if let Some(fams) = fams_by_person.get(&p.id) {
            for fx in fams {
                out.push_str(&format!("1 FAMS {fx}\n"));
            }
        }
        if let Some(famc) = famc_by_person.get(&p.id) {
            for fx in famc {
                out.push_str(&format!("1 FAMC {fx}\n"));
            }
        }
    }

    for u in unions {
        let Some(fx) = union_xref.get(&u.id) else {
            continue;
        };
        out.push_str(&format!("0 {fx} FAM\n"));
        if let Some(pa) = person_xref.get(&u.partner_a_id) {
            out.push_str(&format!("1 HUSB {pa}\n"));
        }
        if let Some(pb_id) = u.partner_b_id {
            if let Some(pb) = person_xref.get(&pb_id) {
                out.push_str(&format!("1 WIFE {pb}\n"));
            }
        }
        if let Some(kids) = children_by_union.get(&u.id) {
            for cid in kids {
                if let Some(cx) = person_xref.get(cid) {
                    out.push_str(&format!("1 CHIL {cx}\n"));
                }
            }
        }
        if matches!(
            u.union_type,
            UnionType::Marriage | UnionType::Divorced | UnionType::Widowed
        ) || u.start_date.is_some()
        {
            out.push_str("1 MARR\n");
            if let Some(sdate) = u.start_date {
                out.push_str(&format!(
                    "2 DATE {}\n",
                    format_gedcom_date(sdate, DatePrecision::Exact)
                ));
            }
        }
        if matches!(u.union_type, UnionType::Divorced | UnionType::Separated) {
            out.push_str("1 DIV\n");
            if let Some(edate) = u.end_date {
                out.push_str(&format!(
                    "2 DATE {}\n",
                    format_gedcom_date(edate, DatePrecision::Exact)
                ));
            }
        }
    }

    out.push_str("0 TRLR\n");
    out
}

/// Parses standard GEDCOM 5.5.1 / 7.0 individuals and family units.
pub fn parse_gedcom(input: &str) -> ParsedGedcom {
    enum CurrentRecord {
        None,
        Indi(ParsedGedcomPerson),
        Fam(ParsedGedcomFamily),
    }

    let mut result = ParsedGedcom::default();
    let mut current = CurrentRecord::None;
    let mut sub_tag: Option<String> = None;

    let flush = |rec: CurrentRecord, out: &mut ParsedGedcom| match rec {
        CurrentRecord::Indi(p) => out.people.push(p),
        CurrentRecord::Fam(f) => out.families.push(f),
        CurrentRecord::None => {}
    };

    for raw_line in input.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(3, ' ');
        let Some(level_str) = parts.next() else {
            continue;
        };
        let Ok(level) = level_str.parse::<u8>() else {
            continue;
        };
        let Some(second) = parts.next() else {
            continue;
        };
        let third = parts.next().map(str::trim).unwrap_or("");

        if level == 0 {
            flush(current, &mut result);
            current = CurrentRecord::None;
            sub_tag = None;

            if second.starts_with('@') && second.ends_with('@') {
                if third == "INDI" {
                    current = CurrentRecord::Indi(ParsedGedcomPerson {
                        xref: second.to_string(),
                        first_name: "Unknown".to_string(),
                        last_name: None,
                        gender: None,
                        birth_date: None,
                        birth_date_precision: DatePrecision::Unknown,
                        death_date: None,
                        death_date_precision: DatePrecision::Unknown,
                        is_living: true,
                        occupation: None,
                        bio: None,
                    });
                } else if third == "FAM" {
                    current = CurrentRecord::Fam(ParsedGedcomFamily {
                        xref: second.to_string(),
                        partner_a_xref: None,
                        partner_b_xref: None,
                        union_type: UnionType::Marriage,
                        start_date: None,
                        end_date: None,
                        child_xrefs: Vec::new(),
                    });
                }
            }
            continue;
        }

        if level == 1 {
            sub_tag = Some(second.to_string());
            match &mut current {
                CurrentRecord::Indi(p) => match second {
                    "NAME" => {
                        let (first, last) = parse_gedcom_name(third);
                        p.first_name = first;
                        p.last_name = last;
                    }
                    "SEX" => {
                        p.gender = match third.to_uppercase().as_str() {
                            "F" => Some("female".to_string()),
                            "M" => Some("male".to_string()),
                            "X" => Some("non_binary".to_string()),
                            _ => None,
                        };
                    }
                    "DEAT" => {
                        p.is_living = false;
                    }
                    "OCCU" if !third.is_empty() => {
                        p.occupation = Some(third.to_string());
                    }
                    "NOTE" if !third.is_empty() => {
                        p.bio = Some(third.to_string());
                    }
                    _ => {}
                },
                CurrentRecord::Fam(f) => match second {
                    "HUSB" if !third.is_empty() => {
                        if f.partner_a_xref.is_none() {
                            f.partner_a_xref = Some(third.to_string());
                        } else {
                            f.partner_b_xref = Some(third.to_string());
                        }
                    }
                    "WIFE" if !third.is_empty() => {
                        if f.partner_a_xref.is_none() {
                            f.partner_a_xref = Some(third.to_string());
                        } else {
                            f.partner_b_xref = Some(third.to_string());
                        }
                    }
                    "CHIL" if !third.is_empty() => {
                        f.child_xrefs.push(third.to_string());
                    }
                    "DIV" => {
                        f.union_type = UnionType::Divorced;
                    }
                    _ => {}
                },
                CurrentRecord::None => {}
            }
        } else if level == 2 && second == "DATE" {
            let (date, precision) = parse_gedcom_date(third);
            match (&mut current, sub_tag.as_deref()) {
                (CurrentRecord::Indi(p), Some("BIRT")) => {
                    p.birth_date = date;
                    p.birth_date_precision = precision;
                }
                (CurrentRecord::Indi(p), Some("DEAT")) => {
                    p.is_living = false;
                    p.death_date = date;
                    p.death_date_precision = precision;
                }
                (CurrentRecord::Fam(f), Some("MARR")) => {
                    f.start_date = date;
                }
                (CurrentRecord::Fam(f), Some("DIV")) => {
                    f.end_date = date;
                }
                _ => {}
            }
        }
    }

    flush(current, &mut result);

    for f in &mut result.families {
        if f.partner_a_xref.is_some() && f.partner_b_xref.is_none() {
            f.union_type = UnionType::SingleParent;
        }
    }

    result
}

fn sanitize_line(s: &str) -> String {
    s.replace(['\r', '\n'], " ").trim().to_string()
}

fn gender_to_gedcom(gender: Option<&str>) -> Option<&'static str> {
    match gender.map(|g| g.to_lowercase()).as_deref() {
        Some("female" | "f") => Some("F"),
        Some("male" | "m") => Some("M"),
        Some("non_binary" | "x") => Some("X"),
        _ => None,
    }
}

pub fn format_gedcom_date(date: NaiveDate, precision: DatePrecision) -> String {
    let month = GEDCOM_MONTHS[(date.month() - 1) as usize];
    match precision {
        DatePrecision::Year => format!("{}", date.year()),
        DatePrecision::Approximate => format!("ABT {}", date.year()),
        DatePrecision::Month => format!("{month} {}", date.year()),
        DatePrecision::Exact | DatePrecision::Unknown => {
            format!("{} {month} {}", date.day(), date.year())
        }
    }
}

pub fn parse_gedcom_date(raw: &str) -> (Option<NaiveDate>, DatePrecision) {
    let trimmed = raw.trim().to_uppercase();
    if trimmed.is_empty() {
        return (None, DatePrecision::Unknown);
    }

    let (is_approx, rest) = if let Some(s) = trimmed
        .strip_prefix("ABT ")
        .or_else(|| trimmed.strip_prefix("EST "))
        .or_else(|| trimmed.strip_prefix("CAL "))
    {
        (true, s.trim())
    } else {
        (false, trimmed.as_str())
    };

    let tokens: Vec<&str> = rest.split_whitespace().collect();
    match tokens.as_slice() {
        [day_s, mon_s, year_s] => {
            if let (Ok(d), Some(m), Ok(y)) = (
                day_s.parse::<u32>(),
                parse_month(mon_s),
                year_s.parse::<i32>(),
            ) {
                if let Some(date) = NaiveDate::from_ymd_opt(y, m, d) {
                    return (
                        Some(date),
                        if is_approx {
                            DatePrecision::Approximate
                        } else {
                            DatePrecision::Exact
                        },
                    );
                }
            }
        }
        [mon_s, year_s] => {
            if let (Some(m), Ok(y)) = (parse_month(mon_s), year_s.parse::<i32>()) {
                if let Some(date) = NaiveDate::from_ymd_opt(y, m, 1) {
                    return (
                        Some(date),
                        if is_approx {
                            DatePrecision::Approximate
                        } else {
                            DatePrecision::Month
                        },
                    );
                }
            }
        }
        [year_s] => {
            if let Ok(y) = year_s.parse::<i32>() {
                if let Some(date) = NaiveDate::from_ymd_opt(y, 1, 1) {
                    return (
                        Some(date),
                        if is_approx {
                            DatePrecision::Approximate
                        } else {
                            DatePrecision::Year
                        },
                    );
                }
            }
        }
        _ => {}
    }

    (None, DatePrecision::Unknown)
}

fn parse_month(token: &str) -> Option<u32> {
    GEDCOM_MONTHS
        .iter()
        .position(|&m| m == token)
        .map(|i| (i + 1) as u32)
}

fn parse_gedcom_name(raw: &str) -> (String, Option<String>) {
    if let (Some(start), Some(end)) = (raw.find('/'), raw.rfind('/')) {
        if end > start {
            let given = raw[..start].trim();
            let surname = raw[start + 1..end].trim();
            let first = if given.is_empty() {
                if surname.is_empty() {
                    "Unknown".to_string()
                } else {
                    surname.to_string()
                }
            } else {
                given.to_string()
            };
            let last = if surname.is_empty() || given.is_empty() {
                None
            } else {
                Some(surname.to_string())
            };
            return (first, last);
        }
    }
    let clean = raw.replace('/', "").trim().to_string();
    if clean.is_empty() {
        ("Unknown".to_string(), None)
    } else {
        (clean, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{people::ContactInfo, unions::ChildRelationshipKind};
    use chrono::Utc;

    #[test]
    fn roundtrips_gedcom_individuals_dates_and_families() {
        let owner_id = Uuid::now_v7();
        let dad_id = Uuid::now_v7();
        let mom_id = Uuid::now_v7();
        let kid_id = Uuid::now_v7();
        let union_id = Uuid::now_v7();
        let now = Utc::now();

        let people = vec![
            Person {
                id: dad_id,
                owner_id,
                first_name: "Hassan".to_string(),
                last_name: Some("Rahman".to_string()),
                nickname: None,
                gender: Some("male".to_string()),
                birth_date: NaiveDate::from_ymd_opt(1962, 7, 22),
                birth_date_precision: DatePrecision::Exact,
                death_date: NaiveDate::from_ymd_opt(2021, 11, 1),
                death_date_precision: DatePrecision::Month,
                is_living: false,
                is_self: false,
                avatar_url: None,
                location: None,
                occupation: Some("Engineer".to_string()),
                bio: None,
                contact_info: ContactInfo::default(),
                created_at: now,
                updated_at: now,
            },
            Person {
                id: mom_id,
                owner_id,
                first_name: "Zainab".to_string(),
                last_name: Some("Rahman".to_string()),
                nickname: None,
                gender: Some("female".to_string()),
                birth_date: NaiveDate::from_ymd_opt(1965, 1, 1),
                birth_date_precision: DatePrecision::Approximate,
                death_date: None,
                death_date_precision: DatePrecision::Unknown,
                is_living: true,
                is_self: false,
                avatar_url: None,
                location: None,
                occupation: None,
                bio: None,
                contact_info: ContactInfo::default(),
                created_at: now,
                updated_at: now,
            },
            Person {
                id: kid_id,
                owner_id,
                first_name: "Alice".to_string(),
                last_name: Some("Rahman".to_string()),
                nickname: None,
                gender: Some("female".to_string()),
                birth_date: NaiveDate::from_ymd_opt(1994, 6, 14),
                birth_date_precision: DatePrecision::Exact,
                death_date: None,
                death_date_precision: DatePrecision::Unknown,
                is_living: true,
                is_self: true,
                avatar_url: None,
                location: None,
                occupation: None,
                bio: None,
                contact_info: ContactInfo::default(),
                created_at: now,
                updated_at: now,
            },
        ];

        let unions = vec![UnionRecord {
            id: union_id,
            owner_id,
            partner_a_id: dad_id.min(mom_id),
            partner_b_id: Some(dad_id.max(mom_id)),
            union_type: UnionType::Marriage,
            start_date: NaiveDate::from_ymd_opt(1990, 5, 12),
            end_date: None,
            notes: None,
            created_at: now,
            updated_at: now,
        }];

        let children = vec![UnionChildRecord {
            union_id,
            child_id: kid_id,
            relationship_kind: ChildRelationshipKind::Biological,
            birth_order: Some(1),
            created_at: now,
        }];

        let ged = export_gedcom(&people, &unions, &children);
        assert!(ged.contains("0 HEAD"));
        assert!(ged.contains("1 NAME Hassan /Rahman/"));
        assert!(ged.contains("2 DATE 22 JUL 1962"));
        assert!(ged.contains("2 DATE NOV 2021"));
        assert!(ged.contains("2 DATE ABT 1965"));
        assert!(ged.contains("0 TRLR"));

        let parsed = parse_gedcom(&ged);
        assert_eq!(parsed.people.len(), 3);
        assert_eq!(parsed.families.len(), 1);
        assert_eq!(parsed.families[0].child_xrefs.len(), 1);
        assert!(!parsed.people[0].is_living);
        assert_eq!(parsed.people[0].death_date_precision, DatePrecision::Month);
        assert_eq!(
            parsed.people[1].birth_date_precision,
            DatePrecision::Approximate
        );
    }
}
