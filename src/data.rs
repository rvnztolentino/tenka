//! Engine data. Every file in `data/engines` is compiled into the program.

use std::collections::HashSet;

use serde::Deserialize;

const FILES: &[(&str, &str)] = &[("2jz-gte.toml", include_str!("../data/engines/2jz-gte.toml"))];

/// A published figure together with where, when and by whom it was published.
#[derive(Debug, Clone, Deserialize)]
pub struct Figure<T> {
    #[serde(flatten)]
    pub value: T,
    /// Market the figure applies to, such as "Japan".
    pub market: String,
    /// Model year the figure applies to.
    pub year: u16,
    /// Ids into [`Engine::sources`].
    pub sources: Vec<String>,
    /// Conflicts or caveats worth knowing about.
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Power {
    pub ps: f64,
    pub rpm: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Torque {
    pub nm: f64,
    pub rpm: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Displacement {
    pub cc: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct BoreStroke {
    pub bore_mm: f64,
    pub stroke_mm: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FiringOrder {
    pub order: Vec<u8>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Speed {
    pub rpm: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Fact {
    pub text: String,
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Layout {
    Inline { cylinders: u8 },
}

impl Layout {
    pub fn cylinders(self) -> u8 {
        match self {
            Layout::Inline { cylinders } => cylinders,
        }
    }

    pub fn name(self) -> String {
        match self {
            Layout::Inline { cylinders } => format!("inline-{cylinders}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    Manufacturer,
    Independent,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Source {
    pub id: String,
    pub kind: SourceKind,
    pub name: String,
    pub url: String,
}

/// One engine. A figure that is `None` is shown as "not confirmed".
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Engine {
    pub code: String,
    pub maker: String,
    pub car: String,
    pub description: String,
    pub layout: Layout,
    pub power: Option<Figure<Power>>,
    pub torque: Option<Figure<Torque>>,
    pub displacement: Option<Figure<Displacement>>,
    pub bore_stroke: Option<Figure<BoreStroke>>,
    pub firing_order: Option<Figure<FiringOrder>>,
    pub redline: Option<Figure<Speed>>,
    pub idle: Option<Figure<Speed>>,
    pub fact: Option<Fact>,
    pub sources: Vec<Source>,
}

impl Engine {
    pub fn redline_rpm(&self) -> Option<f64> {
        self.redline.as_ref().map(|f| f.value.rpm)
    }

    /// Power per litre, worked out from the two confirmed figures.
    pub fn ps_per_litre(&self) -> Option<f64> {
        let ps = self.power.as_ref()?.value.ps;
        let cc = self.displacement.as_ref()?.value.cc;
        Some(ps / (cc / 1000.0))
    }

    pub fn source(&self, id: &str) -> Option<&Source> {
        self.sources.iter().find(|s| s.id == id)
    }

    /// Checks the data rules: every figure is backed by a manufacturer source
    /// or by two independent ones, and the numbers agree with each other.
    pub fn check(&self) -> Result<(), String> {
        self.check_figure("power", &self.power)?;
        self.check_figure("torque", &self.torque)?;
        self.check_figure("displacement", &self.displacement)?;
        self.check_figure("bore_stroke", &self.bore_stroke)?;
        self.check_figure("firing_order", &self.firing_order)?;
        self.check_figure("redline", &self.redline)?;
        self.check_figure("idle", &self.idle)?;
        if let Some(fact) = &self.fact {
            self.check_sources("fact", &fact.sources)?;
        }

        let cylinders = self.layout.cylinders();
        if let Some(firing) = &self.firing_order {
            let mut order = firing.value.order.clone();
            order.sort_unstable();
            if !order.iter().copied().eq(1..=cylinders) {
                return Err("firing_order must name every cylinder once".into());
            }
        }
        if let (Some(size), Some(cc)) = (&self.bore_stroke, &self.displacement) {
            let radius_cm = size.value.bore_mm / 20.0;
            let swept = std::f64::consts::PI * radius_cm * radius_cm * size.value.stroke_mm / 10.0
                * f64::from(cylinders);
            if (swept - cc.value.cc).abs() > 2.0 {
                return Err(format!(
                    "bore x stroke gives {swept:.0} cc, not {:.0} cc",
                    cc.value.cc
                ));
            }
        }
        Ok(())
    }

    fn check_figure<T>(&self, name: &str, figure: &Option<Figure<T>>) -> Result<(), String> {
        let Some(figure) = figure else { return Ok(()) };
        if figure.market.is_empty() {
            return Err(format!("{name} has no market"));
        }
        if !(1960..=2030).contains(&figure.year) {
            return Err(format!("{name} has an unlikely year: {}", figure.year));
        }
        self.check_sources(name, &figure.sources)
    }

    fn check_sources(&self, name: &str, ids: &[String]) -> Result<(), String> {
        let mut independent = HashSet::new();
        let mut manufacturer = false;
        for id in ids {
            let source = self
                .source(id)
                .ok_or_else(|| format!("{name} cites unknown source {id}"))?;
            match source.kind {
                SourceKind::Manufacturer => manufacturer = true,
                SourceKind::Independent => {
                    independent.insert(host(&source.url));
                }
            }
        }
        if manufacturer || independent.len() >= 2 {
            Ok(())
        } else {
            Err(format!(
                "{name} needs a manufacturer source or two independent ones"
            ))
        }
    }
}

fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest.split('/').next().unwrap_or(rest);
    host.strip_prefix("www.").unwrap_or(host)
}

/// Loads every engine, highest redline first. Unknown redlines go last.
pub fn load() -> Result<Vec<Engine>, String> {
    let mut engines = Vec::with_capacity(FILES.len());
    for (file, text) in FILES {
        let engine: Engine = toml::from_str(text).map_err(|e| format!("{file}: {e}"))?;
        engine.check().map_err(|e| format!("{file}: {e}"))?;
        engines.push(engine);
    }
    engines.sort_by(|a, b| {
        let key = |e: &Engine| e.redline_rpm().unwrap_or(0.0);
        key(b).total_cmp(&key(a)).then_with(|| a.code.cmp(&b.code))
    });
    Ok(engines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> Engine {
        load().unwrap().remove(0)
    }

    #[test]
    fn all_engine_files_load_and_follow_the_data_rules() {
        assert_eq!(load().unwrap().len(), FILES.len());
    }

    #[test]
    fn power_per_litre_is_derived() {
        assert!((engine().ps_per_litre().unwrap() - 93.4).abs() < 0.05);
    }

    #[test]
    fn missing_figures_make_derived_figures_unknown() {
        let mut e = engine();
        e.displacement = None;
        assert!(e.ps_per_litre().is_none());
        assert!(e.check().is_ok());
    }

    #[test]
    fn one_independent_source_is_not_enough() {
        let mut e = engine();
        e.redline.as_mut().unwrap().sources.truncate(1);
        assert!(e.check().is_err());
    }

    #[test]
    fn firing_order_must_cover_every_cylinder() {
        let mut e = engine();
        e.firing_order.as_mut().unwrap().value.order[0] = 2;
        assert!(e.check().is_err());
    }
}
