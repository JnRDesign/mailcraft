// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! A search saved in Favorites counts its unread mail, as a folder's row does (#2626).

use mailcraft_model::SearchFavorite;
use serde_json::json;

use crate::list::saved_search_unread;
use crate::{Session, sample};

fn session() -> Session {
    let now = mailcraft_time::DateTime::new(mailcraft_time::Date::new(2026, 10, 14).unwrap(), 16, 0, 0).unwrap().to_timestamp(0);
    Session::at(sample::mailbox(now, 0), now, 0)
}

fn saved(query: &str, scope: &str, folder: u64) -> SearchFavorite {
    SearchFavorite { id: 1, name: "Saved".into(), query: query.into(), scope: scope.into(), folder }
}

/// What the list shows of the search's unread mail, built the way a click on its row builds it.
fn listed_unread(s: &mut Session, fav: &SearchFavorite) -> u64 {
    s.run("folder.select", &json!({"id": fav.folder})).unwrap();
    s.run("view.filter", &json!({"value": "unread"})).unwrap();
    let found = s.run("view.search", &json!({"query": fav.query, "scope": fav.scope})).unwrap()["found"].as_u64().unwrap();
    s.run("view.search", &json!({"query": ""})).unwrap();
    s.run("view.filter", &json!({"value": "all"})).unwrap();
    found
}

#[test]
fn the_count_is_what_the_search_lists_unread() {
    let mut s = session();
    let inbox = s.view.folder;
    for (query, scope) in [("the", "everywhere"), ("the", "folder"), ("has:attachment", "mailbox"), ("from:ada", "subfolders")] {
        let fav = saved(query, scope, inbox);
        let counted = saved_search_unread(&s, &fav).unwrap() as u64;
        assert_eq!(counted, listed_unread(&mut s, &fav), "{query} in {scope}");
    }
    assert!(saved_search_unread(&s, &saved("the", "everywhere", inbox)).unwrap() > 0, "the sample has unread mail the search finds");
}

#[test]
fn reading_a_message_it_finds_takes_it_off_the_count() {
    let mut s = session();
    let fav = saved("the", "everywhere", s.view.folder);
    let before = saved_search_unread(&s, &fav).unwrap();
    let query = mailcraft_model::search::Query::parse("the").on(s.today(), s.prefs.week_start);
    let offset = s.offset_at(0);
    let one = s.mailbox.messages.values().find(|m| !m.read && query.matches(m, offset)).map(|m| m.id).unwrap();
    s.run("mail.markRead", &json!({"ids": [one]})).unwrap();
    assert_eq!(saved_search_unread(&s, &fav), Some(before - 1));
}

#[test]
fn a_search_with_nothing_to_look_in_counts_nothing() {
    let s = session();
    // Its folder was removed: a click searches whatever folder is open, so no count is right.
    assert_eq!(saved_search_unread(&s, &saved("the", "folder", 0)), None);
    // Every mailbox needs no folder.
    assert!(saved_search_unread(&s, &saved("the", "everywhere", 0)).is_some());
    assert_eq!(saved_search_unread(&s, &saved("   ", "everywhere", s.view.folder)), None);
    // A scope the file got wrong is the folder's, as `search.favorite` would have refused it.
    assert_eq!(saved_search_unread(&s, &saved("the", "inbox", s.view.folder)), saved_search_unread(&s, &saved("the", "folder", s.view.folder)));
}
