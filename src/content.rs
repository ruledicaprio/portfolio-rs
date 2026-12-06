//! Case studies, compiled from `content/systems/*.md` by `build.rs`.

#[derive(Debug)]
pub struct System {
    pub slug: &'static str,
    pub title: &'static str,
    pub tagline: &'static str,
    pub order: i64,
    pub role: &'static str,
    pub period: &'static str,
    pub status: Status,
    pub track: Track,
    pub domain: &'static str,
    pub repo: Option<&'static str>,
    pub stack: &'static [&'static str],
    pub metrics: &'static [Metric],
    pub decisions: &'static [Decision],
    pub body: &'static [Segment],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Production,
    Released,
    Development,
    Prototype,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Production => "production",
            Status::Released => "released",
            Status::Development => "in development",
            Status::Prototype => "prototype",
        }
    }
}

/// How the project is presented: core backend work, a product with its users, or own tooling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Track {
    Backend,
    Product,
    Tooling,
}

impl Track {
    pub fn as_str(self) -> &'static str {
        match self {
            Track::Backend => "backend",
            Track::Product => "product",
            Track::Tooling => "tooling",
        }
    }
}

#[derive(Debug)]
pub struct Metric {
    pub label: &'static str,
    pub value: &'static str,
    pub source: &'static str,
    pub note: Option<&'static str>,
}

#[derive(Debug)]
pub struct Decision {
    pub title: &'static str,
    pub context: &'static str,
    pub options: &'static [&'static str],
    pub decision: &'static str,
    pub tradeoff: &'static str,
    pub verification: &'static str,
}

/// Rendered body: HTML, with each decision at its place. `Decision(i)` indexes `System::decisions`.
#[derive(Debug)]
pub enum Segment {
    Html(&'static str),
    Decision(usize),
}

include!(concat!(env!("OUT_DIR"), "/content.rs"));

/// Sorted by `order` at build time.
pub fn system(slug: &str) -> Option<&'static System> {
    SYSTEMS.iter().find(|s| s.slug == slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_systems_sorted_by_order() {
        let slugs: Vec<_> = SYSTEMS.iter().map(|s| s.slug).collect();
        assert_eq!(
            slugs,
            [
                "alarmi",
                "synthpass",
                "vikendica",
                "rusttask",
                "dxf-workbench"
            ]
        );
        assert!(SYSTEMS.windows(2).all(|w| w[0].order < w[1].order));
    }

    #[test]
    fn tracks_as_decided() {
        let tracks: Vec<_> = SYSTEMS.iter().map(|s| (s.slug, s.track)).collect();
        assert_eq!(
            tracks,
            [
                ("alarmi", Track::Backend),
                ("synthpass", Track::Backend),
                ("vikendica", Track::Product),
                ("rusttask", Track::Tooling),
                ("dxf-workbench", Track::Tooling),
            ]
        );
    }

    #[test]
    fn every_metric_has_a_source() {
        for s in SYSTEMS {
            for m in s.metrics {
                assert!(!m.source.trim().is_empty(), "{}: {}", s.slug, m.label);
            }
        }
    }

    #[test]
    fn every_decision_appears_once_in_its_body() {
        for s in SYSTEMS {
            let mut placed: Vec<_> = s
                .body
                .iter()
                .filter_map(|seg| match seg {
                    Segment::Decision(i) => Some(*i),
                    Segment::Html(_) => None,
                })
                .collect();
            placed.sort_unstable();
            assert_eq!(
                placed,
                (0..s.decisions.len()).collect::<Vec<_>>(),
                "{}",
                s.slug
            );
        }
    }

    #[test]
    fn lookup_by_slug() {
        assert_eq!(system("synthpass").map(|s| s.title), Some("SynthPass"));
        assert!(system("nope").is_none());
    }
}
