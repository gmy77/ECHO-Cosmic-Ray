//! Confronto tra il flusso di protoni in orbita e il proxy GCR al suolo.
//! Le misure hanno risposte strumentali e unità diverse: non sono additive.

use crate::{api, charts::{self, Axis, Series}, model::{OULU_SOLAR_MIN, ROME_SOLAR_MIN}, state::{self, Data}, *};

const DAY: i64 = 86_400;

fn window(now: i64, data: &[(i64, f64)]) -> Vec<(i64, f64)> {
    data.iter().copied().filter(|(t, v)| *t >= now - DAY && *t <= now && v.is_finite() && *v > 0.0).collect()
}

// Raggruppamento dei conteggi al minuto: evita di disegnare il rumore di un
// singolo minuto e lascia un buco se mancano almeno tre campioni su cinque.
fn neutron_bins(data: &[(i64, f64)], now: i64, reference: f64) -> Vec<(f64, f64)> {
    let mut bins: Vec<(i64, f64, usize)> = Vec::new();
    for (t, v) in window(now, data) {
        let b = t.div_euclid(300) * 300;
        match bins.last_mut() {
            Some(last) if last.0 == b => { last.1 += v; last.2 += 1; }
            _ => bins.push((b, v, 1)),
        }
    }
    bins.into_iter().filter(|(t, _, n)| *n >= 3 && *t >= now - DAY && *t + 300 <= now)
        .map(|(t, sum, n)| ((t + 150 - now) as f64 / 3600.0, (sum / n as f64 / reference - 1.0) * 100.0)).collect()
}

fn time_axis() -> Axis {
    Axis::linear(-24.0, 0.0, [-24, -18, -12, -6, 0].into_iter().map(|h| (h as f64, if h == 0 { "Ora".into() } else { format!("{h} h") })).collect())
}

fn fmt_flux(v: f64) -> String {
    if v < 0.001 { format!("{v:.2e}") } else { it(v, 3) }
}

fn latest(data: &[(i64, f64)], now: i64, unit: &str, format: fn(f64) -> String) -> String {
    match data.last().filter(|(t, _)| *t <= now) {
        Some((t, v)) => format!("{} {unit} · {} UTC{}", format(*v), api::iso_minute(*t), if now - t > 3600 { " · dato non recente" } else { "" }),
        None => "Dato non disponibile".into(),
    }
}

fn label(text: &str) -> View {
    TextBlock::new().text(text).font_size(12.0).foreground(SOFT).text_wrapping(TextWrapping::Wrap).into()
}

fn panel(title: &str, accent: Color, body: View) -> View {
    Border::new().background(CARD_BG).border_brush(CARD_BORDER)
        .border_thickness(Thickness::uniform(1.0)).corner_radius(12.0).padding(Thickness::uniform(14.0))
        .content(StackPanel::new().spacing(12.0).children((
            TextBlock::new().text(title).font_size(18.0).font_weight(FontWeight::SEMI_BOLD).foreground(accent), body,
        )))
}

pub(crate) fn page(data: &Data, now: i64) -> View {
    let proton = [(&data.protons, AMBER, "≥10 MeV"), (&data.protons50, GREEN, "≥50 MeV"), (&data.protons100, VIOLET, "≥100 MeV")];
    let solar: Vec<Series> = proton.iter().map(|(s, color, _)| Series {
        points: window(now, s).iter().map(|(t, v)| ((*t - now) as f64 / 3600.0, *v)).collect(),
        color: *color, thickness: 2.0, max_gap: 0.13,
    }).collect();
    let mut lo: f64 = 0.01;
    let mut hi: f64 = 10.0;
    for (_, v) in solar.iter().flat_map(|s| s.points.iter()) { lo = lo.min(*v); hi = hi.max(*v); }
    let low = lo.log10().floor() as i32;
    let high = hi.log10().ceil() as i32;
    let solar_ticks = (low..=high).map(|p| (10f64.powi(p), format!("1e{p}"))).collect();
    let solar_chart: View = if solar.iter().any(|s| s.points.len() >= 2) {
        scaled(charts::plot(850.0, 210.0, time_axis(), Axis::log(10f64.powi(low), 10f64.powi(high), solar_ticks), solar, vec![], false))
    } else { label("Serie GOES delle ultime 24 ore non disponibile.") };
    let metric = |i: usize| {
        let (s, color, energy) = proton[i];
        let peak = state::max_between(s, now - DAY, now + 1).map(fmt_flux).unwrap_or_else(|| "—".into());
        StackPanel::new().spacing(3.0).children((
            legend_item(color, energy),
            label(&latest(s, now, "pfu", fmt_flux)),
            label(&format!("Massimo osservato 24 h: {peak} pfu")),
        ))
    };
    let solar_panel = panel("SOLE · protoni energetici GOES (SEP)", AMBER, StackPanel::new().spacing(10.0).children((
        label("Flusso integrale in orbita (pfu = particelle/cm²/s/sr), scala logaritmica. I canali sono soglie cumulative: non vanno sommati. Il fondo GOES non è necessariamente solare."),
        Grid::new().columns([GridLength::STAR, GridLength::STAR, GridLength::STAR]).column_spacing(10.0).children((cell(0, metric(0)), cell(1, metric(1)), cell(2, metric(2)))),
        solar_chart,
    )));

    let neutron = [(&data.oulu, OULU_COLOR, OULU_SOLAR_MIN, "Oulu · 0,8 GV"), (&data.rome, ROME_COLOR, ROME_SOLAR_MIN, "Roma · 6,2 GV")];
    let ground: Vec<Series> = neutron.iter().map(|(s, color, reference, _)| Series {
        points: neutron_bins(s, now, *reference), color: *color, thickness: 2.0, max_gap: 0.13,
    }).collect();
    // Statistiche sulle stesse medie effettivamente disegnate, senza interpolare.
    let summaries: Vec<_> = ground.iter().map(|series| {
        let last = series.points.last().map(|(_, v)| *v);
        let min = series.points.iter().map(|(_, v)| *v).reduce(f64::min);
        let max = series.points.iter().map(|(_, v)| *v).reduce(f64::max);
        (last, min, max, series.points.len())
    }).collect();
    let mut lo: f64 = 0.0;
    let mut hi: f64 = 0.0;
    for (_, v) in ground.iter().flat_map(|s| s.points.iter()) { lo = lo.min(*v); hi = hi.max(*v); }
    let pad = ((hi - lo) * 0.1).max(0.5);
    let ticks = nice_ticks(lo - pad, hi + pad, 5).into_iter().map(|v| (v, format!("{} %", it(v, 1)))).collect();
    let ground_chart: View = if ground.iter().any(|s| s.points.len() >= 2) {
        scaled(charts::plot(850.0, 210.0, time_axis(), Axis::linear(lo-pad, hi+pad, ticks), ground, vec![], true))
    } else { label("Serie NMDB delle ultime 24 ore non disponibile.") };
    let metric_nm = |i: usize| {
        let (s, color, _, name) = neutron[i];
        let (last, min, max, count) = summaries[i];
        let variation = last.map(|v| format!("{} %", it_signed(v, 1))).unwrap_or_else(|| "—".into());
        let range = match (min, max) {
            (Some(lo), Some(hi)) => format!("24 h: da {} a {} % · {count} intervalli validi", it_signed(lo, 1), it_signed(hi, 1)),
            _ => "24 h: dati insufficienti".into(),
        };
        Border::new().background(Color::argb(18, color.r, color.g, color.b))
            .border_brush(Color::argb(125, color.r, color.g, color.b)).border_thickness(Thickness::uniform(1.0))
            .corner_radius(8.0).padding(Thickness::uniform(10.0)).content(
                StackPanel::new().spacing(4.0).children((
                    TextBlock::new().text(name).font_size(14.0).font_weight(FontWeight::SEMI_BOLD).foreground(color),
                    TextBlock::new().text(variation).font_size(25.0).font_weight(FontWeight::SEMI_BOLD).foreground(color),
                    label("Ultima media 5 min del grafico rispetto al minimo solare"),
                    label(&latest(s, now, "conteggi/s", |v| it(v, 2))),
                    label(&range),
                )),
            )
    };
    let ground_panel = panel("OLTRE IL SOLE · indicatore dei raggi cosmici galattici (GCR)", CYAN, StackPanel::new().spacing(10.0).children((
        label("Neutroni secondari rilevati al suolo da NMDB. Medie di 5 minuti, variazione rispetto al minimo solare di riferimento di ciascuna stazione. Durante un GLE il segnale può includere particelle solari."),
        Grid::new().columns([GridLength::STAR, GridLength::STAR]).column_spacing(10.0).children((cell(0, metric_nm(0)), cell(1, metric_nm(1)))),
        ground_chart,
    )));
    let indicators = panel("Interpretazione dei segnali", VIOLET, StackPanel::new().spacing(6.0).children((
        label("GOES in aumento + neutroni in aumento: candidato evento solare molto energetico (GLE), da verificare sulla rete di stazioni."),
        label("Neutroni in diminuzione: possibile schermatura della componente galattica da perturbazioni interplanetarie (calo di Forbush)."),
        label("I due grafici condividono la finestra temporale ma non misurano lo stesso flusso. Non è possibile ricavare una percentuale Sole/Galassia o distinguere l'origine di ogni particella da questi dati."),
    )));
    StackPanel::new().spacing(14.0).children((solar_panel, ground_panel, indicators))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutron_bins_require_coverage_and_keep_gaps() {
        let points = vec![(0, 100.0), (60, 110.0), (120, 120.0), (300, 100.0), (600, 80.0), (660, 90.0), (720, 100.0)];
        let bins = neutron_bins(&points, 900, 100.0);
        assert_eq!(bins.len(), 2);
        assert!((bins[0].1 - 10.0).abs() < 1e-10);
        assert!((bins[1].1 + 10.0).abs() < 1e-10);
    }
}
