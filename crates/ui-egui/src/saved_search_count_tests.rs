// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! A search saved in Favorites shows its unread mail beside its name, as a folder's row does (#2626).

use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::people_view::testing::{self, Window};

fn window() -> Window {
    let mut w = testing::window("view.mail");
    let _ = w.state_mut().execute("ui.dismissReminder", json!({"all": true}));
    w.run_steps(2);
    w
}

/// Saves `query` searched across every mailbox as "Saved", and returns its id.
fn save(w: &mut Window, query: &str) -> u64 {
    let saved = w.state_mut().execute("search.favorite", json!({"name": "Saved", "query": query, "scope": "everywhere"})).unwrap();
    w.run_steps(2);
    saved["id"].as_u64().unwrap()
}

#[test]
fn a_saved_search_shows_how_much_of_what_it_finds_is_unread() {
    let mut w = window();
    let id = save(&mut w, "the");
    let fav = w.state().session.mailbox.search_favorites[0].clone();
    let n = mailcraft_engine::list::saved_search_unread(&w.state().session, &fav).unwrap();
    assert!(n > 0);
    let pill = w.state().hit.rect("searchFavoriteCount", id).expect("the count beside the name");
    let row = w.state().hit.rect("searchFavorite", id).unwrap();
    assert!(row.contains_rect(pill) && pill.min.x > row.center().x, "flush right in its row");
    // A screen reader hears it with the name.
    w.get_by_label(&format!("Saved, {}", crate::tln!(n, "{n} unread", "{n} unread")));
}

#[test]
fn reading_what_it_finds_takes_the_count_away() {
    let mut w = window();
    let id = save(&mut w, "the");
    assert!(w.state().hit.rect("searchFavoriteCount", id).is_some());
    let unread: Vec<u64> = w.state().session.mailbox.messages.values().filter(|m| !m.read).map(|m| m.id).collect();
    w.state_mut().execute("mail.markRead", json!({"ids": unread})).unwrap();
    w.run_steps(2);
    assert!(w.state().hit.rect("searchFavoriteCount", id).is_none(), "nothing unread, no count");
    w.get_by_label("Saved");
}

#[test]
fn a_search_that_finds_nothing_unread_shows_no_count() {
    let mut w = window();
    let id = save(&mut w, "zzqqxx-nowhere");
    assert!(w.state().hit.rect("searchFavoriteCount", id).is_none());
}
