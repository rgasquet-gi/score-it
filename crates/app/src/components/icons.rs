// SPDX-License-Identifier: Apache-2.0
//! Inline stroke icons (no icon font, no request).

use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Dice,
    Trophy,
    Friends,
    User,
    Plus,
    Back,
    Check,
    Search,
    Share,
    Star,
    Crown,
    Chevron,
    Trash,
    Edit,
}

fn path(icon: Icon) -> &'static str {
    match icon {
        Icon::Dice => "M7 4h10a3 3 0 0 1 3 3v10a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3zM9 9h.01M15 15h.01M15 9h.01M9 15h.01M12 12h.01",
        Icon::Trophy => "M8 21h8M12 17v4M7 4h10v5a5 5 0 0 1-10 0zM7 6H4a3 3 0 0 0 3 4M17 6h3a3 3 0 0 1-3 4",
        Icon::Friends => "M9 11.5a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM2.5 20a6.5 6.5 0 0 1 13 0M16 4.5a3.5 3.5 0 0 1 0 7M18 14a6 6 0 0 1 3.5 6",
        Icon::User => "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21a8 8 0 0 1 16 0",
        Icon::Plus => "M12 5v14M5 12h14",
        Icon::Back => "M15 6l-6 6 6 6",
        Icon::Check => "M5 12.5l4.5 4.5L19 7.5",
        Icon::Search => "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM20 20l-3.5-3.5",
        Icon::Share => "M12 3v12M7 8l5-5 5 5M5 14v5a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-5",
        Icon::Star => "M12 3l2.6 5.6 6 .7-4.5 4.1 1.2 6-5.3-3-5.3 3 1.2-6L3.4 9.3l6-.7z",
        Icon::Crown => "M3 18l-1-12 6 5 4-8 4 8 6-5-1 12z",
        Icon::Chevron => "M9 6l6 6-6 6",
        Icon::Trash => "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3",
        Icon::Edit => "M4 20h4L19 9l-4-4L4 16zM13.5 6.5l4 4",
    }
}

pub fn icon(icon: Icon) -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor"
            stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d=path(icon)/>
        </svg>
    }
}
