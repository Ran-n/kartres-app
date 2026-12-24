/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:27:04.437585
+ Revised: 	2026/12/24 12:39:26.462840
*/

//! One measure over time, as a line. The point touched, or else the last one, says its value and its day over the
//! line; a list only screen readers find holds the same values as text.

use dioxus::prelude::*;
use kartres_ui_shared::App;
use kartres_ui_shared::words::short_date;

/// The points drawn at most: more would sit closer than a finger can choose.
const MOST: usize = 120;
/// The drawing's size, in its own units.
const WIDTH: f64 = 340.0;
const HEIGHT: f64 = 170.0;
/// The room for the scale on the left, and over and under the line.
const LEFT: f64 = 34.0;
const EDGE: f64 = 14.0;

/// A value on a day.
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    /// When, in Unix seconds.
    pub at: i64,
    /// How much.
    pub value: f64,
    /// The value as text.
    pub text: String,
}

/// The values in the scale: round numbers that hold every point.
fn scale(points: &[Point]) -> Vec<f64> {
    let low = points.iter().map(|p| p.value).fold(f64::INFINITY, f64::min);
    let high = points.iter().map(|p| p.value).fold(f64::NEG_INFINITY, f64::max);
    let steps = [1.0, 2.0, 5.0, 10.0, 20.0, 25.0, 50.0, 100.0, 200.0, 500.0];
    let fits = |step: &&f64| (high / **step).ceil() - (low / **step).floor() <= 4.0;
    let step = steps.iter().find(fits).copied().unwrap_or(1_000.0);
    let mut ticks = vec![(low / step).floor() * step];
    while ticks.last().is_some_and(|&top| top < high) || ticks.len() < 2 {
        ticks.push(ticks.last().map_or(0.0, |top| top + step));
    }
    ticks
}

/// The chart; empty below two points, since one makes no line.
#[component]
pub fn Chart(name: String, points: Vec<Point>) -> Element {
    let lang = App::get().lang();
    let points = points.split_off(points.len().saturating_sub(MOST));
    let mut touched = use_signal(|| None::<i64>);
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return rsx! {};
    };
    let shown = points.iter().find(|p| Some(p.at) == touched()).unwrap_or(last).clone();
    let says = rsx! {
        div { class: "reading", role: "status",
            strong { {shown.text.clone()} }
            span { class: "mute", {short_date(lang, shown.at)} }
        }
    };
    if points.len() < 2 {
        return says;
    }
    let ticks = scale(&points);
    let (low, high) = (ticks[0], ticks[ticks.len() - 1]);
    #[expect(
        clippy::cast_precision_loss,
        reason = "seconds between two sessions are far below 2^52"
    )]
    let x = |at: i64| {
        let whole = ((last.at - first.at) as f64).max(1.0);
        LEFT + (at - first.at) as f64 / whole * (WIDTH - LEFT - EDGE)
    };
    let y = |value: f64| HEIGHT - EDGE - (value - low) / (high - low) * (HEIGHT - 2.0 * EDGE);
    let line: Vec<String> = points
        .iter()
        .map(|p| format!("{:.1} {:.1}", x(p.at), y(p.value)))
        .collect();
    let line = format!("M{}", line.join("L"));
    let area = format!("{line}V{:.1}H{LEFT}Z", y(low));
    let (dot_x, dot_y) = (x(shown.at), y(shown.value));
    // each point answers for the space halfway to its neighbours
    let middle = |a: &Point, b: &Point| f64::midpoint(x(a.at), x(b.at));
    let slots = points.iter().enumerate().map(|(i, p)| {
        let from = if i == 0 { 0.0 } else { middle(&points[i - 1], p) };
        let to = points.get(i + 1).map_or(WIDTH, |next| middle(p, next));
        (p.at, from, to - from)
    });
    rsx! {
        {says}
        ul { class: "spoken", aria_label: "{name}",
            for point in points.iter().rev() {
                li { key: "{point.at}", "{short_date(lang, point.at)}: {point.text}" }
            }
        }
        svg { class: "chart", view_box: "0 0 {WIDTH} {HEIGHT}", role: "img", "aria-label": "{name}: {first.text} → {last.text}",
            for tick in ticks {
                line { key: "{tick}", class: "grid", x1: "{LEFT}", x2: "{WIDTH}", y1: "{y(tick)}", y2: "{y(tick)}" }
                text { x: "{LEFT - 6.0}", y: "{y(tick) + 4.0}", text_anchor: "end", "{tick}" }
            }
            path { class: "wash", d: area }
            line { class: "hair", x1: "{dot_x}", x2: "{dot_x}", y1: "{EDGE}", y2: "{y(low)}" }
            path { class: "trace", d: line }
            circle { class: "dot", cx: "{dot_x}", cy: "{dot_y}", r: "5" }
            for (at, from, width) in slots {
                rect { key: "{at}", x: "{from}", y: "0", width: "{width}", height: "{HEIGHT}", fill: "transparent",
                    onpointerenter: move |_| touched.set(Some(at)), onpointerdown: move |_| touched.set(Some(at)) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(values: &[f64]) -> Vec<Point> {
        let point = |&value: &f64| Point {
            at: 0,
            value,
            text: String::new(),
        };
        values.iter().map(point).collect()
    }

    #[test]
    fn the_scale_is_round_and_holds_every_point() {
        assert_eq!(scale(&points(&[80.4, 82.1])), [80.0, 81.0, 82.0, 83.0]);
        assert_eq!(scale(&points(&[20.0, 104.0])), [0.0, 50.0, 100.0, 150.0]);
        assert_eq!(scale(&points(&[80.0, 80.0])), [80.0, 81.0]);
    }
}
