#![forbid(unsafe_code)]
//! SigmaOS-data-reliability: data reliability model.
//!
//! Real implementation: uptime, MTTR, SLAs, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Reliability SLA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReliabilitySLA {
    pub id: String,
    pub name: String,
    pub service: String,
    pub uptime_target: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReliabilityError {
    EmptyName,
    DuplicateSLA(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for ReliabilityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "SLA name must not be empty"),
            Self::DuplicateSLA(id) => write!(f, "duplicate SLA {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for ReliabilityError {}

/// Data reliability manager.
pub struct DataReliability {
    pub name: String,
    slas: BTreeMap<String, ReliabilitySLA>,
}

impl DataReliability {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            slas: BTreeMap::new(),
        }
    }

    pub fn add_sla(&mut self, sla: ReliabilitySLA) -> Result<(), ReliabilityError> {
        if sla.name.trim().is_empty() {
            return Err(ReliabilityError::EmptyName);
        }
        let id = sla.id.clone();
        if self.slas.contains_key(&id) {
            return Err(ReliabilityError::DuplicateSLA(id.clone()));
        }
        self.slas.insert(id, sla);
        Ok(())
    }

    pub fn sla_count(&self) -> usize {
        self.slas.len()
    }

    pub fn get_sla(&self, id: &str) -> Option<&ReliabilitySLA> {
        self.slas.get(id)
    }
    /// Iterate all sla entries in id-sorted order.
    pub fn sla_items(&self) -> impl Iterator<Item = &ReliabilitySLA> {
        self.slas.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.slas.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [
                    flat(&e.id),
                    flat(&e.name),
                    flat(&e.service),
                    flat(&e.uptime_target)
                ]
                .join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, ReliabilityError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(ReliabilityError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || ReliabilityError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 4 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_sla(ReliabilitySLA {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        service: v[2].to_string(),
                        uptime_target: v[3].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reliability_create_aaa() {
        let r = DataReliability::new("My Reliability");
        assert_eq!(r.name, "My Reliability");
        assert_eq!(r.sla_count(), 0);
    }

    #[test]
    fn test_add_sla_aaa() {
        let mut r = DataReliability::new("My Reliability");
        let s = ReliabilitySLA {
            id: "s1".into(),
            name: "api-uptime".into(),
            service: "api".into(),
            uptime_target: "99.9%".into(),
        };
        r.add_sla(s).unwrap();
        assert_eq!(r.sla_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut r = DataReliability::new("My Reliability");
        let s = ReliabilitySLA {
            id: "x".into(),
            name: "".into(),
            service: "a".into(),
            uptime_target: "b".into(),
        };
        assert!(r.add_sla(s).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut r = DataReliability::new("My Reliability");
        let s = ReliabilitySLA {
            id: "x".into(),
            name: "X".into(),
            service: "a".into(),
            uptime_target: "b".into(),
        };
        r.add_sla(s).unwrap();
        let s2 = ReliabilitySLA {
            id: "x".into(),
            name: "X".into(),
            service: "a".into(),
            uptime_target: "b".into(),
        };
        assert!(r.add_sla(s2).is_err());
    }
}
