//! Keeps `docs/ENGINES.md` in step with the engine data.
//!
//! After changing an engine, write the page again with
//! `TENKA_WRITE_DOCS=1 cargo test --test engine_docs`.

use std::fmt::Write;
use std::path::Path;

use tenka::data::{self, Engine, Figure, Layout, SourceKind};

#[test]
fn engine_page_matches_the_data() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/ENGINES.md");
    let expected = page(&data::load().unwrap());
    if std::env::var_os("TENKA_WRITE_DOCS").is_some() {
        std::fs::write(&path, &expected).unwrap();
    }
    let found = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        found.replace("\r\n", "\n") == expected,
        "docs/ENGINES.md is out of date; see the top of tests/engine_docs.rs"
    );
}

fn page(engines: &[Engine]) -> String {
    let mut out = String::from(
        "# Engines and sources\n\n\
        <!-- Written by tests/engine_docs.rs from data/engines. Do not edit. -->\n\n\
        Every figure in tenka, with its market, model year and sources. A figure is\n\
        confirmed by the manufacturer or by two independent sources that agree.\n\
        Anything else is shown as \"not confirmed\".\n\n\
        | Engine | Car | Power | Torque | Displacement | Bore × stroke | Firing order | Redline |\n\
        |---|---|---|---|---|---|---|---|\n",
    );
    for e in engines {
        let row = [
            format!("[{}](#{})", e.code, e.code.to_lowercase()),
            format!("{} {}", e.maker, e.car),
            cell(&e.power, |v| format!("{} PS @ {}", v.ps, v.rpm)),
            cell(&e.torque, |v| format!("{:.0} N·m @ {}", v.nm, v.rpm)),
            cell(&e.displacement, |v| {
                format!("{} cc {}", v.cc, e.layout.name())
            }),
            match e.layout {
                Layout::Rotary { .. } => "rotary".into(),
                _ => cell(&e.bore_stroke, |v| {
                    format!("{:.1} × {:.1} mm", v.bore_mm, v.stroke_mm)
                }),
            },
            cell(&e.firing_order, |v| order(&v.order)),
            cell(&e.redline, |v| format!("{} rpm", v.rpm)),
        ];
        writeln!(out, "| {} |", row.join(" | ")).unwrap();
    }
    for e in engines {
        writeln!(out, "\n## {}\n\n{} {}\n", e.code, e.maker, e.car).unwrap();
        line(&mut out, e, "Power", &e.power, |v| {
            format!("{} PS @ {} rpm", v.ps, v.rpm)
        });
        line(&mut out, e, "Torque", &e.torque, |v| {
            format!("{:.1} N·m @ {} rpm", v.nm, v.rpm)
        });
        line(&mut out, e, "Displacement", &e.displacement, |v| {
            format!("{} cc", v.cc)
        });
        line(&mut out, e, "Bore × stroke", &e.bore_stroke, |v| {
            format!("{:.1} × {:.1} mm", v.bore_mm, v.stroke_mm)
        });
        line(&mut out, e, "Firing order", &e.firing_order, |v| {
            order(&v.order)
        });
        line(&mut out, e, "Redline", &e.redline, |v| {
            format!("{} rpm", v.rpm)
        });
        line(&mut out, e, "Idle", &e.idle, |v| format!("{} rpm", v.rpm));
        for (name, reason) in &e.unconfirmed {
            let name = name.replace('_', " ");
            writeln!(out, "- **Not confirmed: {name}.** {reason}").unwrap();
        }
        if let Some(fact) = &e.fact {
            let links = links(e, &fact.sources);
            writeln!(out, "- **Fact:** {} {links}", fact.text).unwrap();
        }
    }
    out
}

fn order(cylinders: &[u8]) -> String {
    let numbers: Vec<String> = cylinders.iter().map(u8::to_string).collect();
    numbers.join("-")
}

fn cell<T>(figure: &Option<Figure<T>>, text: impl Fn(&T) -> String) -> String {
    figure
        .as_ref()
        .map_or("not confirmed".into(), |f| text(&f.value))
}

fn line<T>(
    out: &mut String,
    engine: &Engine,
    name: &str,
    figure: &Option<Figure<T>>,
    text: impl Fn(&T) -> String,
) {
    let Some(f) = figure else { return };
    let (value, links) = (text(&f.value), links(engine, &f.sources));
    write!(
        out,
        "- **{name}:** {value} ({}, {}) {links}",
        f.market, f.year
    )
    .unwrap();
    if let Some(note) = &f.note {
        write!(out, " {note}").unwrap();
    }
    out.push('\n');
}

fn links(engine: &Engine, ids: &[String]) -> String {
    let link = |id: &String| {
        let source = engine.source(id).unwrap();
        let mark = match source.kind {
            SourceKind::Manufacturer => " (manufacturer)",
            _ => "",
        };
        format!("[{}]({}){mark}", source.name, source.url)
    };
    let links: Vec<String> = ids.iter().map(link).collect();
    format!("{}.", links.join(", "))
}
