//! The picker's rules, each by a test of the extension's `test/product.test.js`
//! (0.5.0) where it holds one; `fixed` is its `fixedRng` (always 0).

use super::*;
use crate::tools::names::answer;
use serde_json::{Value, json};

/// Filters as a case gives them.
type Asked = &'static [(&'static str, &'static [&'static str])];

fn entry(name: &str, change: impl FnOnce(&mut Entry)) -> Entry {
    let text = |all: &[&str]| all.iter().map(|value| value.to_string()).collect();
    let mut entry = Entry {
        name: name.into(),
        gender: vec!["female".into()],
        language_ethnicity: "english".into(),
        mythology: None,
        race: Some("human".into()),
        age: text(&["adult"]),
        era: text(&["contemporary"]),
        role: text(&["neutral"]),
        intelligence: Some("average".into()),
        allure: Some("pleasant".into()),
        commonness: Some("uncommon".into()),
        genre: text(&["sliceOfLife"]),
        themes: Vec::new(),
    };
    change(&mut entry);
    entry
}

fn surname(name: &str, change: impl FnOnce(&mut Entry)) -> Entry {
    entry(name, |entry| {
        entry.gender = Vec::new();
        entry.intelligence = None;
        entry.age = Vec::new();
        change(entry);
    })
}

fn culture(culture: &str) -> impl FnOnce(&mut Entry) {
    move |entry: &mut Entry| entry.language_ethnicity = culture.into()
}

fn filters(given: &[(&'static str, &[&str])]) -> Filters {
    given
        .iter()
        .map(|(field, values)| (*field, values.iter().map(|v| v.to_string()).collect()))
        .collect()
}

fn names(first_names: Vec<Entry>, last_names: Vec<Entry>) -> Names {
    Names {
        first_names,
        last_names,
    }
}

/// The answer the model reads of a pick with every draw 0, on `used`.
fn pick_on(names: &Names, given: &[(&'static str, &[&str])], used: &mut Used) -> Value {
    let picked = pick(
        names,
        &Excluded::default(),
        &filters(given),
        used,
        &mut |_| 0,
    )
    .unwrap();
    serde_json::from_str(&answer::of(&picked, true)).unwrap()
}

fn fresh(names: &Names, given: &[(&'static str, &[&str])]) -> Value {
    pick_on(names, given, &mut Used::default())
}

/// A random source that draws `shares` of its maximum in turn, then 0.
fn scripted(shares: &[f64]) -> impl FnMut(u64) -> u64 + '_ {
    let mut next = shares.iter();
    move |max| (next.next().copied().unwrap_or(0.0) * max as f64) as u64
}

#[test]
fn matches_gender_and_culture_exactly() {
    let all = names(
        vec![
            entry("Bo", |e| {
                e.gender = vec!["male".into()];
                e.language_ethnicity = "japanese".into();
            }),
            entry("Alice", |_| {}),
            entry("Hana", culture("japanese")),
        ],
        vec![
            surname("Tanaka", culture("japanese")),
            surname("Smith", |_| {}),
        ],
    );
    let picked = fresh(
        &all,
        &[
            ("gender", &["female"]),
            ("language_ethnicity", &["japanese"]),
        ],
    );
    assert_eq!(picked["first_name"], "Hana");
    assert_eq!(picked["last_name"], "Tanaka");
    assert!(picked.get("relaxed_filters").is_none());
}

#[test]
fn drops_filters_in_their_order_and_names_them() {
    let all = names(
        vec![entry("Mira", |e| {
            e.language_ethnicity = "slavicRussian".into();
            e.role = vec!["villain".into()];
            e.intelligence = Some("bookish".into());
            e.themes = vec!["regal".into()];
        })],
        vec![surname("Volkov", culture("slavicRussian"))],
    );
    let picked = fresh(
        &all,
        &[
            ("gender", &["female"]),
            ("language_ethnicity", &["slavicRussian"]),
            ("age", &["child"]),
            ("era", &["nearFuture"]),
            ("role", &["villain"]),
            ("intelligence", &["bookish"]),
            ("themes", &["celestial"]),
        ],
    );
    assert_eq!(picked["first_name"], "Mira");
    assert_eq!(
        picked["relaxed_filters"],
        json!(["themes", "intelligence", "role", "age", "era"])
    );
}

#[test]
fn relaxing_puts_back_every_filter_not_part_of_the_conflict() {
    let all = names(
        vec![
            entry("Hana", |e| {
                e.language_ethnicity = "japanese".into();
                e.commonness = Some("rare".into());
            }),
            entry("Alice", |e| e.commonness = Some("common".into())),
        ],
        vec![
            surname("Generic", culture("japanese")),
            surname("Smith", |_| {}),
        ],
    );
    let picked = fresh(
        &all,
        &[
            ("gender", &["nonbinary"]),
            ("language_ethnicity", &["japanese"]),
            ("commonness", &["rare"]),
        ],
    );
    assert_eq!(picked["first_name"], "Hana");
    assert_eq!(picked["relaxed_filters"], json!(["gender"]));
}

#[test]
fn a_filter_as_a_list_matches_any_of_its_values_in_every_kind_of_field() {
    let all = names(
        vec![
            entry("Ann", |e| {
                e.age = vec!["child".into()];
                e.commonness = Some("common".into());
                e.genre = vec!["horror".into()];
            }),
            entry("Bob", |e| {
                e.gender = vec!["male".into()];
                e.age = vec!["elder".into()];
                e.commonness = Some("rare".into());
                e.genre = vec!["western".into()];
            }),
        ],
        vec![surname("Generic", |_| {})],
    );
    let cases: [(Asked, &str); 4] = [
        (&[("gender", &["male"])], "Bob"),
        (&[("age", &["elder", "nope"])], "Bob"),
        (&[("commonness", &["rare"])], "Bob"),
        (&[("genre", &["western", "nope"])], "Bob"),
    ];
    for (given, name) in cases {
        let picked = fresh(&all, given);
        assert_eq!(picked["first_name"], name, "{given:?}");
        assert!(picked.get("relaxed_filters").is_none());
    }
    let era = names(
        vec![
            entry("Eleanor", |e| {
                e.era = vec!["victorian".into(), "midcentury".into()]
            }),
            entry("Beatrice", |e| e.era = vec!["ancient".into()]),
        ],
        vec![surname("Generic", |_| {})],
    );
    assert_eq!(
        fresh(&era, &[("era", &["midcentury"])])["first_name"],
        "Eleanor"
    );
}

#[test]
fn a_name_comes_back_only_once_every_fitting_name_is_used() {
    let all = names(
        vec![
            entry("Hana", culture("japanese")),
            entry("Yuki", culture("japanese")),
        ],
        vec![surname("Tanaka", culture("japanese"))],
    );
    let mut used = Used::default();
    let japanese: &[(&'static str, &[&str])] = &[("language_ethnicity", &["japanese"])];
    let one = pick_on(&all, japanese, &mut used);
    let two = pick_on(&all, japanese, &mut used);
    assert_ne!(one["first_name"], two["first_name"]);
    assert_eq!(used.first.len(), 2);
    let three = pick_on(&all, japanese, &mut used);
    assert_eq!(used.first.len(), 1);
    assert!(used.first.contains(&format!(
        "japanese/{}",
        three["first_name"].as_str().unwrap()
    )));
}

#[test]
fn a_name_used_in_one_culture_stays_free_in_another() {
    let all = names(
        vec![
            entry("Noah", culture("hebrew")),
            entry("Noah", |_| {}),
            entry("Eli", |_| {}),
        ],
        vec![
            surname("Cohen", culture("hebrew")),
            surname("Cohen", |_| {}),
            surname("Smith", |_| {}),
        ],
    );
    let mut used = Used::default();
    pick_on(&all, &[("language_ethnicity", &["hebrew"])], &mut used);
    let other = pick_on(&all, &[("language_ethnicity", &["english"])], &mut used);
    assert_eq!(other["first_name"], "Noah");
    assert_eq!(other["last_name"], "Cohen");
}

#[test]
fn the_surname_is_of_the_first_names_culture() {
    let all = names(
        vec![entry("Hana", culture("japanese"))],
        vec![
            surname("Tanaka", culture("japanese")),
            surname("Smith", |_| {}),
        ],
    );
    assert_eq!(fresh(&all, &[])["last_name"], "Tanaka");
}

#[test]
fn a_culture_without_surnames_and_a_god_get_a_single_name() {
    let dragon = names(
        vec![entry("Paarthurnax", |e| {
            e.language_ethnicity = "fantasyDragon".into();
            e.race = Some("dragon".into());
        })],
        vec![surname("Smith", |_| {})],
    );
    let picked = fresh(&dragon, &[]);
    assert_eq!(picked["first_name"], "Paarthurnax");
    assert!(picked.get("last_name").is_none() && picked.get("last_name_role").is_none());
    let god = names(
        vec![entry("Shiva", |e| {
            e.language_ethnicity = "hindi".into();
            e.race = Some("mythical".into());
            e.mythology = Some("hindu".into());
        })],
        vec![surname("Sharma", culture("hindi"))],
    );
    let picked = fresh(&god, &[]);
    assert!(picked.get("last_name").is_none());
    assert_eq!(picked["mythology"], "hindu");
}

#[test]
fn the_surname_never_repeats_the_first_name() {
    let all = names(
        vec![entry("Agus", |_| {})],
        vec![surname("Agus", |_| {}), surname("Wijaya", |_| {})],
    );
    assert_eq!(fresh(&all, &[])["last_name"], "Wijaya");
}

#[test]
fn a_surname_of_the_other_gender_is_never_given_but_an_ambiguous_one_takes_any() {
    let male = vec![entry("Piotr", |e| e.gender = vec!["male".into()])];
    let kowalska = || surname("Kowalska", |e| e.gender = vec!["female".into()]);
    let both = names(male.clone(), vec![kowalska(), surname("Wojcik", |_| {})]);
    assert_eq!(fresh(&both, &[])["last_name"], "Wojcik");
    assert!(
        fresh(&names(male, vec![kowalska()]), &[])
            .get("last_name")
            .is_none()
    );
    let sasha = names(
        vec![entry("Sasha", |e| e.gender = vec!["ambiguous".into()])],
        vec![kowalska()],
    );
    assert_eq!(fresh(&sasha, &[])["last_name"], "Kowalska");
}

#[test]
fn a_genre_makes_fitting_names_likelier_and_leaves_none_out() {
    // T unused names carrying it take a pick with chance T/20.
    let plain: Vec<Entry> = (0..5).map(|i| entry(&format!("P{i}"), |_| {})).collect();
    let tagged = |n: usize| -> Vec<Entry> {
        (0..n)
            .map(|i| entry(&format!("H{i}"), |e| e.genre = vec!["horror".into()]))
            .collect()
    };
    let at = |count: usize, chance: f64, used: &mut Used| {
        let all = names(
            [plain.clone(), tagged(count)].concat(),
            vec![surname("Generic", |_| {})],
        );
        let picked = pick(
            &all,
            &Excluded::default(),
            &filters(&[("genre", &["horror"])]),
            used,
            &mut scripted(&[chance, 0.0]),
        )
        .unwrap();
        assert!(picked.relaxed.is_empty());
        picked.first.name.clone()
    };
    assert_eq!(at(3, 0.14, &mut Used::default()), "H0");
    assert_eq!(at(3, 0.16, &mut Used::default()), "P0");
    assert_eq!(at(20, 0.999, &mut Used::default()), "H0");
    assert_eq!(at(0, 0.0, &mut Used::default()), "P0");
    let mut used = Used::default();
    used.first
        .extend(["english/H0".to_string(), "english/H1".to_string()]);
    assert_eq!(
        at(3, 0.06, &mut used),
        "P0",
        "one unused horror name: chance 0.05"
    );
    // Nor does a genre make another filter drop.
    let ann = names(
        vec![
            entry("Ann", |e| {
                e.age = vec!["child".into()];
                e.genre = vec!["horror".into()];
            }),
            entry("Bea", |_| {}),
        ],
        vec![surname("Generic", |_| {})],
    );
    let picked = fresh(&ann, &[("age", &["adult"]), ("genre", &["horror"])]);
    assert_eq!(picked["first_name"], "Bea");
    assert!(picked.get("relaxed_filters").is_none());
}

/// The share in percent of each class (common, uncommon, rare) over 2000
/// evenly spread draws, each on the used names `used` gives.
fn shares(all: &[Entry], given: &[(&'static str, &[&str])], used: impl Fn() -> Used) -> [i64; 3] {
    let all = names(all.to_vec(), vec![surname("Generic", |_| {})]);
    let draws = 2000;
    let mut count = [0; 3];
    for k in 0..draws {
        let mut draw = |max: u64| (k as f64 / draws as f64 * max as f64) as u64;
        let picked = pick(
            &all,
            &Excluded::default(),
            &filters(given),
            &mut used(),
            &mut draw,
        )
        .unwrap();
        count[class_of(picked.first)] += 1;
    }
    count.map(|n| (100.0 * n as f64 / draws as f64).round() as i64)
}

fn classes(common: usize, uncommon: usize, rare: usize) -> Vec<Entry> {
    [("common", common), ("uncommon", uncommon), ("rare", rare)]
        .into_iter()
        .flat_map(|(class, n)| {
            (0..n).map(move |i| {
                entry(&format!("{class}{i}"), |e| {
                    e.commonness = Some(class.into())
                })
            })
        })
        .collect()
}

#[test]
fn the_pick_leans_to_common_names_unless_a_commonness_is_asked() {
    let common = |all: Vec<Entry>| shares(&all, &[], Used::default)[0];
    assert_eq!(common(classes(20, 10, 10)), 85);
    assert_eq!(common(classes(10, 5, 20)), 85);
    assert_eq!(common(classes(18, 1, 1)), 90);
    assert_eq!(
        common(classes(1, 0, 20)),
        (100.0 * 36.0 / 56.0_f64).round() as i64
    );
    assert_eq!(
        common(classes(1, 20, 0)),
        (100.0 * 6.0 / 26.0_f64).round() as i64
    );
    // Set from the unused names: an uncommon one 6x a rare one once the common are used.
    let all = classes(10, 10, 10);
    let common_used = || Used {
        first: (0..10).map(|i| format!("english/common{i}")).collect(),
        last: Default::default(),
    };
    assert_eq!(shares(&all, &[], common_used), [0, 86, 14]);
    // A commonness asked for keeps the pick even.
    let asked = shares(
        &classes(1, 0, 19),
        &[("commonness", &["common", "rare"])],
        Used::default,
    );
    assert_eq!(asked[0], 5);
}

/// The extension's R12.
#[test]
fn an_age_is_no_filter_and_not_relaxed_where_every_era_is_past() {
    let all = names(
        vec![
            entry("Bess", |e| {
                e.age = vec!["adult".into(), "elder".into()];
                e.era = vec!["victorian".into()];
            }),
            entry("Zoe", |e| e.age = vec!["child".into()]),
        ],
        Vec::new(),
    );
    let ask = |era: &[&str]| {
        let picked = fresh(&all, &[("age", &["child"]), ("era", era)]);
        (
            picked["first_name"].as_str().unwrap().to_string(),
            picked["relaxed_filters"].clone(),
        )
    };
    let given = |name: &str, relaxed: Value| (name.to_string(), relaxed);
    assert_eq!(ask(&["victorian"]), given("Bess", Value::Null));
    let past = ["victorian", "ancient", "nineteenTwenties", "midcentury"];
    assert_eq!(ask(&past), given("Bess", Value::Null));
    assert_eq!(ask(&["contemporary"]), given("Zoe", Value::Null));
    // A present era among them keeps the age, as does none.
    assert_eq!(ask(&["victorian", "modern"]), given("Bess", json!(["age"])));
    assert_eq!(fresh(&all, &[("age", &["child"])])["first_name"], "Zoe");
    // The age left out does not come back with the era relaxed.
    assert_eq!(ask(&["midcentury"]).1, json!(["era"]));
}

/// `n` names, each changed by `change`, which is told its place.
fn many(prefix: &str, n: usize, change: impl Fn(usize, &mut Entry)) -> Vec<Entry> {
    (0..n)
        .map(|i| entry(&format!("{prefix}{i}"), |e| change(i, e)))
        .collect()
}

/// The extension's R15-2.
#[test]
fn under_twenty_names_the_sound_filters_are_dropped_until_twenty_fit() {
    // 40 names, the first `n` of them rustic and striking.
    let mixed = |n: usize| {
        many("N", 40, |i, e| {
            if i < n {
                e.themes = vec!["rustic".into()];
                e.allure = Some("striking".into());
            }
        })
    };
    let last = |first: Vec<Entry>, given: Asked| {
        let all = names(first, vec![surname("Generic", |_| {})]);
        let none = Excluded::default();
        let mut used = Used::default();
        let picked = pick(&all, &none, &filters(given), &mut used, &mut |max| max - 1).unwrap();
        (picked.first.name.clone(), picked.relaxed)
    };
    let asked: Asked = &[("themes", &["rustic"])];
    let both: Asked = &[("themes", &["rustic"]), ("gender", &["female"])];
    assert_eq!(last(mixed(19), both).1, ["themes"]);
    assert_eq!(last(mixed(19), asked).0, "N39");
    assert_eq!(last(mixed(20), asked), ("N19".to_string(), vec![]));
    // Dropped in their order, and no further than 20 names need.
    let mut regal = mixed(20);
    for (i, entry) in regal.iter_mut().enumerate() {
        entry.themes = match i < 3 {
            true => vec!["regal".into()],
            false => Vec::new(),
        };
    }
    let asked: Asked = &[
        ("themes", &["regal"]),
        ("allure", &["striking"]),
        ("role", &["neutral"]),
    ];
    assert_eq!(last(regal, asked), ("N19".to_string(), vec!["themes"]));
    // No other filter is dropped for a small group of names.
    let mut few = many("E", 30, |_, _| {});
    few.push(entry("Nia", |e| {
        e.gender = vec!["male".into()];
        e.age = vec!["child".into()];
        e.commonness = Some("rare".into());
        e.role = vec!["villain".into()];
    }));
    let asked: Asked = &[
        ("gender", &["male"]),
        ("age", &["child"]),
        ("commonness", &["rare"]),
        ("role", &["villain"]),
    ];
    assert_eq!(last(few, asked), ("Nia".to_string(), vec!["role"]));
    // What conflicted only with one dropped for too few names comes back.
    let heroes = many("H", 5, |_, e| {
        e.role = vec!["hero".into()];
        e.commonness = Some("common".into());
    });
    let rare = many("R", 30, |_, e| e.commonness = Some("rare".into()));
    let asked: Asked = &[("commonness", &["rare"]), ("role", &["hero"])];
    let picked = last([heroes, rare].concat(), asked);
    assert_eq!(picked, ("R29".to_string(), vec!["role"]));
}

/// The extension's "a name of several genders answers with one the request
/// asked for" and "settling the gender draws only for a name with several left".
#[test]
fn a_name_of_several_genders_answers_with_one_and_its_surname_follows() {
    let several = || vec!["female".into(), "male".into(), "ambiguous".into()];
    let all = names(
        vec![entry("Sasha", |e| e.gender = several())],
        vec![
            surname("Kovar", |e| e.gender = vec!["male".into()]),
            surname("Kovarova", |e| e.gender = vec!["female".into()]),
        ],
    );
    let none = Excluded::default();
    let answers = |given: Asked| {
        let mut answers = std::collections::BTreeSet::new();
        for (a, b) in [0.0, 0.5, 0.99].map(|a| [(a, 0.0), (a, 0.99)]).concat() {
            // The pick, then the gender where it is drawn, then the surname.
            let (mut draws, shares) = (0, [0.0, a, b]);
            let mut rng = |max: u64| {
                draws += 1;
                (shares[(draws - 1).min(2)] * max as f64) as u64
            };
            let mut used = Used::default();
            let picked = pick(&all, &none, &filters(given), &mut used, &mut rng).unwrap();
            let relaxed = match picked.relaxed.is_empty() {
                true => "",
                false => " relaxed",
            };
            answers.insert(format!(
                "{} {}{relaxed}",
                picked.gender.unwrap(),
                picked.last.unwrap().name
            ));
        }
        Vec::from_iter(answers)
    };
    let either = ["ambiguous Kovar", "ambiguous Kovarova"];
    assert_eq!(answers(&[("gender", &["male"])]), ["male Kovar"]);
    assert_eq!(answers(&[("gender", &["female"])]), ["female Kovarova"]);
    assert_eq!(answers(&[("gender", &["ambiguous"])]), either);
    assert_eq!(answers(&[]), ["female Kovarova", "male Kovar"]);
    assert_eq!(
        answers(&[("gender", &["nonbinary"])]),
        ["female Kovarova relaxed", "male Kovar relaxed"]
    );
    assert_eq!(
        answers(&[("gender", &["male", "ambiguous"])]),
        [either[0], either[1], "male Kovar"]
    );
    // It draws only where several are left.
    let draws = |gender: Vec<String>, given: Asked| {
        let all = names(
            vec![entry("Ann", |e| e.gender = gender)],
            vec![surname("Generic", |_| {})],
        );
        let mut asked = Vec::new();
        let mut rng = |max: u64| {
            asked.push(max);
            0
        };
        let mut used = Used::default();
        pick(&all, &none, &filters(given), &mut used, &mut rng).unwrap();
        asked
    };
    assert_eq!(draws(vec!["ambiguous".into()], &[]), [DRAW, 1]);
    assert_eq!(draws(several(), &[("gender", &["male"])]), [DRAW, 1]);
    assert_eq!(draws(several(), &[]), [DRAW, 2, 1]);
}

/// The extension's R15-1.
#[test]
fn a_class_the_excluded_names_empty_relaxes_and_a_culture_s_surnames_are_none() {
    let leo = || entry("Leo", |e| e.commonness = Some("common".into()));
    let smith = || vec![surname("Smith", |_| {})];
    let excluded = Excluded::new("Leo, Smith", &[]);
    let common = filters(&[("commonness", &["common"])]);
    let all = names(vec![leo(), entry("Ada", |_| {})], smith());
    let mut used = Used::default();
    let picked = pick(&all, &excluded, &common, &mut used, &mut |_| 0).unwrap();
    assert_eq!(picked.first.name, "Ada");
    assert_eq!(picked.relaxed, ["commonness"]);
    assert!(picked.last.is_none());
    // A list that empties all first names fails.
    let none = names(vec![leo()], smith());
    let failed = pick(&none, &excluded, &common, &mut used, &mut |_| 0);
    assert_eq!(
        failed.err().unwrap().to_string(),
        "No first names to pick from"
    );
}
