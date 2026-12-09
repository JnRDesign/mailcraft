// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! People arranged by first name (#1702): "Aisha Rahman" before "Ben Ahmad", favourites first,
//! and arranging by name still goes by the last name.

use mailcraft_model::{AccountChoice, Contact, Id};
use serde_json::json;

use super::sorted_of;
use crate::{PeopleSort, Session};

const NOW: i64 = 1_790_000_000;

/// A mailbox with only these contacts, by first and last name (or a display name alone).
fn session(people: &[(&str, &str, &str)]) -> (Session, Vec<Id>) {
    let mut s = Session::at(crate::sample::mailbox(NOW, 0), NOW, 0);
    s.mailbox.contacts.clear();
    let ids = people
        .iter()
        .map(|(first, last, shown)| {
            s.mailbox.add_contact(Contact { first: (*first).into(), last: (*last).into(), display_name: (*shown).into(), ..Default::default() })
        })
        .collect();
    (s, ids)
}

fn names(s: &Session) -> Vec<String> {
    sorted_of(s, "", AccountChoice::All).iter().filter_map(|id| s.mailbox.contact(*id)).map(Contact::name).collect()
}

#[test]
fn by_first_name_the_list_runs_as_the_names_are_shown() {
    let (mut s, _) = session(&[("Chong Wei", "Tan", ""), ("Ben", "Ahmad", ""), ("Aisha", "Rahman", ""), ("", "", "Zed Display")]);
    assert_eq!(names(&s), ["Ben Ahmad", "Aisha Rahman", "Chong Wei Tan", "Zed Display"], "by name is by the last name");
    assert_eq!(s.run("people.arrange", &json!({"by": "firstName"})).unwrap()["by"], "firstName");
    assert_eq!(s.view.people_sort, PeopleSort::FirstName);
    assert_eq!(names(&s), ["Aisha Rahman", "Ben Ahmad", "Chong Wei Tan", "Zed Display"]);
    s.run("people.arrange", &json!({"by": "name"})).unwrap();
    assert_eq!(names(&s), ["Ben Ahmad", "Aisha Rahman", "Chong Wei Tan", "Zed Display"]);
}

#[test]
fn favourites_stay_first_by_first_name() {
    let (mut s, ids) = session(&[("Aisha", "Rahman", ""), ("Zara", "Ali", "")]);
    s.mailbox.contact_mut(ids[1]).unwrap().favorite = true;
    s.run("people.arrange", &json!({"by": "firstName"})).unwrap();
    assert_eq!(names(&s), ["Zara Ali", "Aisha Rahman"]);
}

#[test]
fn a_contact_without_a_first_name_goes_by_the_name_shown() {
    let c =
        |first: &str, last: &str, shown: &str| Contact { first: first.into(), last: last.into(), display_name: shown.into(), ..Default::default() };
    assert_eq!(c("Aisha", "Rahman", "Dr Rahman").first_last(), "Aisha Rahman");
    assert_eq!(c("", "Rahman", "").first_last(), "Rahman");
    assert_eq!(c("", "", "Lumen Studio").first_last(), "Lumen Studio");
}

#[test]
fn an_arrangement_it_doesnt_know_is_refused() {
    let (mut s, _) = session(&[("Aisha", "Rahman", "")]);
    assert!(s.run("people.arrange", &json!({"by": "nickname"})).is_err());
    assert_eq!(s.view.people_sort, PeopleSort::Name);
}
