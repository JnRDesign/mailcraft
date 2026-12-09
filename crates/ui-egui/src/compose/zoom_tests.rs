// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The message being written follows the zoom of the message being read (`view.zoom`, #2484):
//! its text is laid out larger or smaller on the screen, Ctrl with the wheel over it steps it, and
//! what is sent keeps its own sizes.

use egui::vec2;
use serde_json::json;

use super::super::tests::{Window, type_in, writing};
use super::{Which, caret_rect};

/// How far right the caret stands after the text typed, as the body was last laid out.
fn end_of_text(h: &mut Window) -> f32 {
    h.run_steps(3);
    let end = h.state().session.compose.as_ref().unwrap().body.text().text().chars().count();
    caret_rect(&h.ctx, h.state(), Which::Message, end).min.x
}

fn html(h: &Window) -> String {
    mailcraft_mime_model::rich::to_html(h.state().session.compose.as_ref().unwrap().body.text())
}

#[test]
fn the_text_being_written_is_laid_out_larger_and_sent_as_it_is() {
    let mut h = writing();
    type_in(&mut h, "Zoom in on the draft");
    let (width, sent) = (end_of_text(&mut h), html(&h));
    assert!(width > 0.0);

    h.state_mut().execute("view.zoom", json!({"value": 200})).unwrap();
    let wide = end_of_text(&mut h);
    assert!((wide - 2.0 * width).abs() < 0.1 * width, "{width} → {wide}");
    assert_eq!(html(&h), sent, "the zoom is the screen's alone");

    h.state_mut().execute("view.zoomReset", json!({})).unwrap();
    assert!((end_of_text(&mut h) - width).abs() < 0.5);
}

#[test]
fn ctrl_and_the_wheel_over_the_message_being_written_zoom_it() {
    let mut h = writing();
    type_in(&mut h, "Hello");
    h.run_steps(2);
    let Some(body) = h.state().hit.rect("composeBody", 0) else { panic!("no body drawn") };
    h.event(egui::Event::PointerMoved(body.min + vec2(20.0, 8.0)));
    h.step();
    h.event(egui::Event::Zoom(1.25));
    h.run_steps(2);
    assert_eq!(h.state().session.prefs.zoom, 110, "one step");
    h.event(egui::Event::Zoom(0.8));
    h.run_steps(2);
    assert_eq!(h.state().session.prefs.zoom, 100, "and back");
}
