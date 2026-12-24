/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:33:50.876697
+ Revised: 	2026/12/24 12:39:17.862070
*/

//! Plans pasted as text, as coaches write them.

use kartres_workout::{WrittenLift, plain_name, read_plan};

fn lift(name: &str, sets: usize, reps: Option<(u32, u32)>) -> WrittenLift {
    WrittenLift {
        name: name.into(),
        sets,
        reps,
        rest_s: None,
        load_g: None,
    }
}

#[test]
fn letters_that_change_length_break_nothing() {
    assert!(read_plan("\u{130}\u{130}4×8 \u{1e9e}\u{1e9e}\n").len() <= 1);
}

#[test]
fn a_list_with_headings() {
    let days = read_plan(
        "Monday - Push:\n1. Bench press 4x8-10, rest 90s\n- Dips: 3 x 12\n\n## Día 2\n* Peso morto 5×5 100,5 kg 3 min\n• Dominadas 3xAMRAP\n",
    );
    assert_eq!(days.len(), 2);
    assert_eq!(
        (days[0].name.as_str(), days[1].name.as_str()),
        ("Monday - Push", "Día 2")
    );
    let bench = WrittenLift {
        rest_s: Some(90),
        ..lift("Bench press", 4, Some((8, 10)))
    };
    assert_eq!(days[0].lifts, [bench, lift("Dips", 3, Some((12, 12)))]);
    let deadlift = WrittenLift {
        rest_s: Some(180),
        load_g: Some(100_500),
        ..lift("Peso morto", 5, Some((5, 5)))
    };
    assert_eq!(days[1].lifts, [deadlift, lift("Dominadas", 3, None)]);
}

#[test]
fn a_table() {
    let days = read_plan("Legs\nExercise\tSets\tReps\tRest\nSquat\t4\t6-8\t120\n| Leg curl | 3 | 12 | 60 s |\n");
    assert_eq!((days.len(), days[0].name.as_str()), (1, "Legs"), "{days:?}");
    let rest: Vec<_> = days[0].lifts.iter().map(|l| (l.sets, l.reps, l.rest_s)).collect();
    assert_eq!(rest, [(4, Some((6, 8)), Some(120)), (3, Some((12, 12)), Some(60))]);
}

#[test]
fn nonsense_gives_nothing_and_never_stops_the_app() {
    for text in [
        "",
        "hello",
        "x",
        "4x",
        "99x99999999999",
        "x 8",
        "İ 3x8",
        "3x8",
        "||||",
        "a\t\t",
        "é×3",
        "0x0",
    ] {
        let days = read_plan(text);
        assert!(
            days.iter()
                .flat_map(|d| &d.lifts)
                .all(|l| l.sets > 0 && !l.name.is_empty()),
            "{text}"
        );
    }
}

#[test]
fn names_are_compared_without_accents_or_signs() {
    assert_eq!(plain_name("Press de Banca"), plain_name("press-de banca "));
    assert_eq!(plain_name("Elevación lateral"), "elevacionlateral");
}
