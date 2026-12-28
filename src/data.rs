//! Engine data. Every file in `data/engines` is compiled into the program.

use std::collections::HashSet;

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::sim::DEFAULT_LIMIT;

macro_rules! engine_files {
    ($($name:literal),+ $(,)?) => {
        &[$(($name, include_str!(concat!("../data/engines/", $name, ".toml")))),+]
    };
}

const FILES: &[(&str, &str)] = engine_files![
    "13b-rew", "1jz-gte", "1lr-gue", "20b-rew", "2jz-gte", "3m", "3s-gte", "4a-ge", "4b11t",
    "4g63t", "6g72", "b16b", "b18c", "c30a", "e07a", "eg33", "ej207", "f20c", "k20a", "rb25det",
    "rb26dett", "s20", "sr20det", "vg30dett", "vr38dett",
];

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
    Inline {
        cylinders: u8,
    },
    Boxer {
        cylinders: u8,
    },
    Rotary {
        rotors: u8,
    },
    V {
        cylinders: u8,
        /// Degrees between the two banks. Only used to draw the engine.
        angle: u8,
        numbering: Numbering,
    },
}

/// How the cylinders of a V engine are numbered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Numbering {
    /// From side to side: 1 faces 2, and 3 faces 4.
    Alternate,
    /// One bank first, then the other: in a V6, 1 faces 4.
    Bank,
}

impl Layout {
    /// Number of cylinders, or of rotors in a rotary.
    pub fn cylinders(self) -> u8 {
        match self {
            Layout::Inline { cylinders }
            | Layout::Boxer { cylinders }
            | Layout::V { cylinders, .. } => cylinders,
            Layout::Rotary { rotors } => rotors,
        }
    }

    pub fn name(self) -> String {
        match self {
            Layout::Inline { cylinders } => format!("inline-{cylinders}"),
            Layout::Boxer { cylinders } => format!("flat-{cylinders}"),
            Layout::Rotary { rotors } => format!("{rotors}-rotor"),
            Layout::V { cylinders, .. } => format!("V{cylinders}"),
        }
    }

    /// Shaft degrees between one firing and the next.
    pub fn firing_interval(self) -> u16 {
        let cycle = match self {
            Layout::Rotary { .. } => 360,
            _ => 720,
        };
        cycle / u16::from(self.cylinders())
    }

    /// The usual firing order for this layout. The animation falls back on it
    /// when an engine has no confirmed order, and the screen says so.
    pub fn typical_order(self) -> Vec<u8> {
        match self {
            Layout::Inline { cylinders: 4 } => vec![1, 3, 4, 2],
            Layout::Inline { cylinders: 6 } => vec![1, 5, 3, 6, 2, 4],
            Layout::Boxer { cylinders: 4 } => vec![1, 3, 2, 4],
            Layout::Boxer { cylinders: 6 } => vec![1, 6, 3, 2, 5, 4],
            Layout::V { cylinders: 10, .. } => vec![1, 2, 9, 10, 3, 4, 5, 6, 7, 8],
            _ => (1..=self.cylinders()).collect(),
        }
    }

    fn check(self) -> Result<(), String> {
        let supported = match self {
            Layout::Inline { cylinders } => (2..=6).contains(&cylinders),
            Layout::Boxer { cylinders } => matches!(cylinders, 2 | 4 | 6),
            Layout::Rotary { rotors } => (1..=4).contains(&rotors),
            Layout::V {
                cylinders, angle, ..
            } => matches!(cylinders, 6 | 8 | 10) && (45..=120).contains(&angle),
        };
        if supported {
            Ok(())
        } else {
            Err(format!("cannot draw a {}", self.name()))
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
    /// Why a figure is missing, for each one that could not be confirmed.
    #[serde(default)]
    pub unconfirmed: BTreeMap<String, String>,
    pub fact: Option<Fact>,
    pub sources: Vec<Source>,
}

impl Engine {
    pub fn redline_rpm(&self) -> Option<f64> {
        self.redline.as_ref().map(|f| f.value.rpm)
    }

    /// Highest rpm the engine reaches on screen. Without a confirmed redline it
    /// only goes to its power peak.
    pub fn top_rpm(&self) -> f64 {
        self.redline_rpm()
            .or(self.power.as_ref().map(|f| f.value.rpm))
            .unwrap_or(DEFAULT_LIMIT)
    }

    /// Whether the power is the 280 PS that Japanese makers agreed not to go
    /// over between 1989 and 2004. Some kept to it for a few years after.
    pub fn is_at_power_limit(&self) -> bool {
        let limit = |f: &Figure<Power>| f.value.ps == 280.0 && f.market == "Japan";
        self.power.as_ref().is_some_and(limit)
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
        self.layout.check()?;
        let is_rotary = matches!(self.layout, Layout::Rotary { .. });
        for (name, is_missing) in [
            ("power", self.power.is_none()),
            ("torque", self.torque.is_none()),
            ("displacement", self.displacement.is_none()),
            ("bore_stroke", self.bore_stroke.is_none() && !is_rotary),
            ("firing_order", self.firing_order.is_none()),
            ("redline", self.redline.is_none()),
        ] {
            if is_missing != self.unconfirmed.contains_key(name) {
                return Err(format!("{name} needs either a figure or a reason"));
            }
        }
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
        let mut all = load().unwrap();
        all.retain(|e| e.code == "2JZ-GTE");
        all.remove(0)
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

        // A gap has to be explained, and an explanation needs a gap.
        assert!(e.check().is_err());
        let reason = "sources disagree".to_owned();
        e.unconfirmed.insert("displacement".into(), reason.clone());
        assert_eq!(e.check(), Ok(()));
        e.unconfirmed.insert("torque".into(), reason);
        assert!(e.check().is_err());
    }

    #[test]
    fn one_independent_source_is_not_enough() {
        let mut e = engine();
        e.redline.as_mut().unwrap().sources.truncate(1);
        assert!(e.check().is_err());
    }

    #[test]
    fn engines_are_sorted_by_redline_with_unknown_ones_last() {
        let redlines: Vec<_> = load().unwrap().iter().map(Engine::redline_rpm).collect();
        let known = redlines.iter().flatten().count();
        assert!(redlines[..known].iter().all(Option::is_some));
        assert!(redlines[..known].is_sorted_by(|a, b| a >= b));
    }

    #[test]
    fn typical_orders_name_every_cylinder_once() {
        for engine in load().unwrap() {
            let mut order = engine.layout.typical_order();
            order.sort_unstable();
            assert!(order.into_iter().eq(1..=engine.layout.cylinders()));
        }
    }

    #[test]
    fn no_source_is_listed_without_being_used() {
        for (file, text) in FILES {
            let e: Engine = toml::from_str(text).unwrap();
            for source in &e.sources {
                let quoted = format!("\"{}\"", source.id);
                assert!(text.matches(&quoted).count() > 1, "{file}: {quoted}");
            }
        }
    }

    #[test]
    fn firing_order_must_cover_every_cylinder() {
        let mut e = engine();
        e.firing_order.as_mut().unwrap().value.order[0] = 2;
        assert!(e.check().is_err());
    }
}
