/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:33:50.692659
+ Revised: 	2026/12/24 12:39:16.182689
*/

//! Reading a plan a coach wrote as plain text: a day's name on a line of its own, then an exercise a line.
//!
//! An exercise is its name followed by its sets and reps, `4x8-10` or `4 x 8`, and perhaps a rest (`90 s`, `2 min`) and
//! a load (`60 kg`). A line copied from a table has them in columns: name, sets, reps, rest. Anything else is a day.

/// A day as it was written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WrittenDay {
    /// Its name; empty when the text begins with an exercise.
    pub name: String,
    /// Its exercises.
    pub lifts: Vec<WrittenLift>,
}

/// An exercise as it was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenLift {
    /// Its name.
    pub name: String,
    /// Its sets.
    pub sets: usize,
    /// The fewest and the most reps; `None` when they are as many as can be done.
    pub reps: Option<(u32, u32)>,
    /// The rest between sets, in seconds, when it was said.
    pub rest_s: Option<u32>,
    /// The load, in grams, when it was said.
    pub load_g: Option<u32>,
}

/// The most sets and reps taken as meant.
const MOST_SETS: u32 = 12;
const MOST_REPS: u32 = 100;

/// What parts the columns of a table.
const TABLE_MARKS: [char; 3] = ['\t', '|', ';'];

/// The days in `text` that hold an exercise.
#[must_use]
pub fn read_plan(text: &str) -> Vec<WrittenDay> {
    let mut days: Vec<WrittenDay> = Vec::new();
    for line in text.lines() {
        let line = unmarked(line);
        if line.is_empty() {
            continue;
        }
        match columns(line).or_else(|| sentence(line)) {
            Some(lift) => {
                if days.is_empty() {
                    days.push(WrittenDay::default());
                }
                days.last_mut().into_iter().for_each(|day| day.lifts.push(lift.clone()));
            }
            // a table's own heading
            None if TABLE_MARKS.iter().any(|&mark| line.contains(mark)) => {}
            None => days.push(WrittenDay {
                name: line.trim_end_matches([':', '*', '#', ' ']).into(),
                lifts: Vec::new(),
            }),
        }
    }
    days.retain(|day| !day.lifts.is_empty());
    days
}

/// The line without a list's mark: `- `, `* `, `1. `, `2) `, `## `.
fn unmarked(line: &str) -> &str {
    let line = line
        .trim()
        .trim_start_matches(['-', '*', '•', '·', '#', '–'])
        .trim_start();
    let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    match line[digits..].strip_prefix(['.', ')']) {
        Some(rest) if digits > 0 && rest.starts_with(' ') => rest.trim(),
        _ => line,
    }
}

/// A line of a table: name, sets, reps and perhaps the rest.
fn columns(line: &str) -> Option<WrittenLift> {
    let mark = TABLE_MARKS.into_iter().find(|&mark| line.contains(mark))?;
    let cells: Vec<&str> = line.trim_matches(mark).split(mark).map(str::trim).collect();
    let [name, sets, reps, rest @ ..] = &cells[..] else {
        return None;
    };
    let said = rest.join(" ").to_lowercase();
    let plain = rest.first().and_then(|cell| cell.parse().ok());
    Some(WrittenLift {
        name: (*name).into(),
        sets: sets_in(sets.parse().ok()?)?,
        reps: range(reps).map(|(reps, _)| reps),
        rest_s: rest_in(&said).or(plain),
        load_g: load_in(&said),
    })
}

/// An exercise in running text: whatever comes before its `sets x reps` is its name.
fn sentence(line: &str) -> Option<WrittenLift> {
    let lower = line.to_lowercase();
    // lower case can change a letter's length, and with it where things are
    let is_alike = line
        .char_indices()
        .map(|(i, _)| i)
        .eq(lower.char_indices().map(|(i, _)| i));
    let line = if is_alike { line } else { &lower };
    let (cross, wide) = lower
        .char_indices()
        .filter(|(_, c)| matches!(c, 'x' | '×' | '*'))
        .map(|(i, c)| (i, c.len_utf8()))
        .find(|&(i, _)| lower[..i].trim_end().ends_with(|c: char| c.is_ascii_digit()))?;
    let before = lower[..cross].trim_end();
    let from = before.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let after = &lower[cross + wide..];
    let (reps, left) = range(after).map_or((None, after), |(reps, left)| (Some(reps), left));
    let name = line[..from]
        .trim()
        .trim_end_matches([':', '-', '–', ',', '(', '.'])
        .trim();
    (!name.is_empty()).then_some(())?;
    Some(WrittenLift {
        name: name.into(),
        sets: sets_in(before[from..].parse().ok()?)?,
        reps,
        rest_s: rest_in(left),
        load_g: load_in(left),
    })
}

fn sets_in(sets: u32) -> Option<usize> {
    (1..=MOST_SETS).contains(&sets).then_some(sets as usize)
}

/// The reps a text begins with, one number or a range, and what follows them.
fn range(text: &str) -> Option<((u32, u32), &str)> {
    let (first, rest) = number(text)?;
    let fits = |reps: &u32| (1..=MOST_REPS).contains(reps);
    let first = Some(first).filter(fits)?;
    let second = rest
        .trim_start()
        .strip_prefix(['-', '–', '/'])
        .and_then(number)
        .filter(|(reps, _)| fits(reps) && *reps >= first);
    Some(second.map_or(((first, first), rest), |(last, rest)| ((first, last), rest)))
}

fn number(text: &str) -> Option<(u32, &str)> {
    let text = text.trim_start();
    let end = text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len());
    Some((text[..end].parse().ok()?, &text[end..]))
}

/// The words of `text` as numbers with what is written right after each: `90 s` and `90s` are both `(90, "s")`.
fn measures(text: &str) -> impl Iterator<Item = (f64, &str)> {
    let starts = text.char_indices().filter(|&(i, c)| {
        let inside = text[..i].ends_with(|p: char| p.is_ascii_digit() || p == '.' || p == ',');
        c.is_ascii_digit() && !inside
    });
    starts.filter_map(|(i, _)| {
        let tail = &text[i..];
        let end = tail
            .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
            .unwrap_or(tail.len());
        let value = tail[..end]
            .trim_end_matches(['.', ','])
            .replace(',', ".")
            .parse()
            .ok()?;
        Some((value, tail[end..].trim_start()))
    })
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "kept between nothing and an hour"
)]
fn rest_in(text: &str) -> Option<u32> {
    measures(text).find_map(|(value, unit)| {
        let word = unit
            .split(|c: char| !c.is_alphabetic() && c != '\'' && c != '"')
            .next()?;
        let seconds = match word {
            "s" | "seg" | "sec" | "sek" | "secs" | "\"" | "''" => value,
            "m" | "min" | "mins" | "minutos" | "minutes" | "'" => value * 60.0,
            _ => return None,
        };
        (0.0..=3_600.0).contains(&seconds).then_some(seconds as u32)
    })
}

fn load_in(text: &str) -> Option<u32> {
    let (value, _) = measures(text).find(|(_, unit)| unit.starts_with("kg") || unit.starts_with("kilo"))?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "kept between nothing and half a tonne"
    )]
    (0.5..=500.0).contains(&value).then_some((value * 1_000.0) as u32)
}

/// A name as it is compared: lower case, without accents, spaces or signs.
#[must_use]
pub fn plain_name(name: &str) -> String {
    let fold = |c: char| match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'ŭ' => 'u',
        'ñ' => 'n',
        'ç' | 'ĉ' => 'c',
        'ĝ' => 'g',
        'ĵ' => 'j',
        'ŝ' => 's',
        'ĥ' => 'h',
        other => other,
    };
    let kept = name.to_lowercase();
    kept.chars().map(fold).filter(|c| c.is_alphanumeric()).collect()
}
