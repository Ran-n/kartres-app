/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.029982
+ Revised: 	2026/12/24 12:39:14.822661
*/

//! The texts and the numbers in every language.

use kartres_i18n::{Lang, clock, count, fill, grams, kilos, percent};

/// The texts with values, with how many each takes.
fn templates(lang: Lang) -> [(&'static str, usize); 30] {
    let t = lang.strings();
    [
        (t.date, 3),
        (t.level, 1),
        (t.cycle_step, 1),
        (t.load_reps, 2),
        (t.more_than_last, 1),
        (t.less_than_last, 1),
        (t.last_time, 3),
        (t.comeback, 1),
        (t.about_minutes, 1),
        (t.trained_days_ago, 1),
        (t.set_number, 1),
        (t.sets_done, 1),
        (t.all_done, 1),
        (t.next_set, 2),
        (t.up_by, 2),
        (t.down_by, 2),
        (t.steady, 1),
        (t.version, 1),
        (t.made_by, 1),
        (t.licence, 1),
        (t.begin, 0),
        (t.reps_only, 1),
        (t.more_reps_than_last, 1),
        (t.fewer_reps_than_last, 1),
        (t.last_time_reps, 2),
        (t.same_reps_as_last, 0),
        (t.questions.days_a_week, 1),
        (t.questions.left_out, 1),
        (t.questions.know_hint, 1),
        (t.questions.ready, 0),
    ]
}

#[test]
fn every_template_has_a_place_for_each_value() {
    for lang in Lang::ALL {
        for (text, values) in templates(lang) {
            for text in text.split('|') {
                assert_eq!(text.matches("{}").count(), values, "{}: {text}", lang.code());
            }
        }
    }
}

#[test]
fn one_of_something_is_not_many() {
    assert_eq!(count(Lang::En.strings().reps_only, 1, &[]), "1 rep");
    for lang in Lang::ALL {
        let t = lang.strings();
        let texts = [
            t.reps_only,
            t.more_reps_than_last,
            t.fewer_reps_than_last,
            t.last_time_reps,
        ];
        for text in texts.into_iter().chain([t.history.best_set, t.accounts.sign_out_loses]) {
            assert_ne!(
                count(text, 1, &["x"]),
                count(text, 2, &["x"]).replace('2', "1"),
                "{}",
                lang.code()
            );
            assert!(!count(text, 2, &["x"]).contains('|'), "{}: {text}", lang.code());
        }
    }
}

#[test]
fn a_locale_finds_its_language() {
    assert_eq!(Lang::from_locale("gl-ES"), Some(Lang::Gl));
    assert_eq!(Lang::from_locale("pt_BR"), Some(Lang::Pt));
    assert_eq!(Lang::from_locale("ja-JP"), None);
}

#[test]
fn numbers_follow_the_language() {
    assert_eq!(
        (kilos(Lang::En, 62_500), kilos(Lang::Gl, 62_500)),
        ("62.5".into(), "62,5".into())
    );
    assert_eq!(kilos(Lang::En, 60_000), "60");
    assert_eq!(
        (kilos(Lang::En, 71_250), kilos(Lang::En, 60_050)),
        ("71.25".into(), "60.05".into())
    );
    assert_eq!(
        (percent(Lang::En, -312), percent(Lang::En, 300)),
        ("3.1".into(), "3".into())
    );
    assert_eq!((clock(41), clock(4_325)), ("0:41".into(), "72:05".into()));
}

#[test]
fn values_fill_their_places_in_order() {
    assert_eq!(fill("{} kg × {}", &["60", "8"]), "60 kg × 8");
    assert_eq!(fill("Begin", &[]), "Begin");
}

#[test]
fn a_weight_is_read_as_people_type_it() {
    assert_eq!((grams("62.5"), grams(" 62,5 ")), (Some(62_500), Some(62_500)));
    let refused = ["", "0", "-5", "abc", "NaN", "inf", "1e9"];
    assert!(refused.iter().all(|text| grams(text).is_none()));
}
