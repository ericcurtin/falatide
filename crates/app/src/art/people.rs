// SPDX-License-Identifier: Apache-2.0
//! The people of Falatide, and Nipper the crab. Flat shapes in a 120 by 120 box.

use dioxus::prelude::*;
use falatide_core::content::Who;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Calm,
    Glad,
    Wow,
}

fn key(who: Who) -> &'static str {
    match who {
        Who::Marta => "who.marta",
        Who::Bruno => "who.bruno",
        Who::Rosa => "who.rosa",
        Who::Lia => "who.lia",
        Who::Nuno => "who.nuno",
        Who::Teo => "who.teo",
        Who::You => "who.you",
    }
}

/// The short name, without the description.
pub fn name(who: Who) -> &'static str {
    crate::text::tr(key(who)).split(',').next().unwrap_or_default()
}

struct Look {
    back: &'static str,
    skin: &'static str,
    shade: &'static str,
    /// Drawn before the face: hair behind the head and the body.
    behind: &'static str,
    /// Drawn after the face: fringe, hats, beards, glasses.
    front: &'static str,
    brow: &'static str,
}

fn look(who: Who) -> Look {
    match who {
        // A lighthouse keeper in a yellow oilskin, hair tied up in a hurry.
        Who::Marta => Look {
            back: "#BFE3E0",
            skin: "#EBB88F",
            shade: "#D99A6E",
            brow: "#4A3230",
            behind: r##"<circle cx="60" cy="20" r="12" fill="#5B3B36"/><circle cx="60" cy="50" r="33" fill="#5B3B36"/>
<path d="M14 124c0-26 18-38 46-38s46 12 46 38z" fill="#FFC247"/><path d="M44 88l16 14 16-14 6 8-22 18-22-18z" fill="#E8A41F"/><rect x="50" y="74" width="20" height="20" rx="8" fill="#D99A6E"/>"##,
            front: r##"<path d="M31 52c-1-22 12-33 29-33s30 11 29 33c-6-10-12-16-20-19-8 5-24 6-38 19z" fill="#6B4740"/><path d="M50 21c6-5 15-5 21 0" stroke="#B98D7B" stroke-width="3" fill="none" stroke-linecap="round"/>"##,
        },
        // The café owner: round face, full beard, coral apron, pencil behind the ear.
        Who::Bruno => Look {
            back: "#FFD9C7",
            skin: "#B97B52",
            shade: "#9C6240",
            brow: "#2B1D1B",
            behind: r##"<path d="M10 124c0-27 20-38 50-38s50 11 50 38z" fill="#FBF4E6"/><path d="M38 90h44l6 34H32z" fill="#FF6B4A"/><path d="M40 78l-2 14M80 78l2 14" stroke="#FF6B4A" stroke-width="6"/><rect x="49" y="72" width="22" height="20" rx="8" fill="#9C6240"/>"##,
            front: r##"<path d="M30 56c0 28 14 36 30 36s30-8 30-36c-4 8-9 11-15 11-6-5-24-5-30 0-6 0-11-3-15-11z" fill="#2B1D1B"/><path d="M29 50c-2-22 12-32 31-32s33 10 31 32c-4-12-10-17-18-18-10 3-32 1-44 18z" fill="#2B1D1B"/><path d="M88 44l12-16" stroke="#FFC247" stroke-width="5" stroke-linecap="round"/><path d="M99 30l2-4" stroke="#1B2350" stroke-width="5" stroke-linecap="round"/>"##,
        },
        // Seventy-eight, scooter helmet, goggles, no intention of slowing down.
        Who::Rosa => Look {
            back: "#F9D5DC",
            skin: "#F2CBAA",
            shade: "#DDA984",
            brow: "#CFCBD6",
            behind: r##"<circle cx="31" cy="62" r="13" fill="#F1EFF5"/><circle cx="89" cy="62" r="13" fill="#F1EFF5"/><path d="M16 124c0-25 17-36 44-36s44 11 44 36z" fill="#7A3E8E"/><path d="M42 89c4 10 32 10 36 0l4 7c-8 12-36 12-44 0z" fill="#FFC247"/><rect x="51" y="74" width="18" height="18" rx="8" fill="#DDA984"/>"##,
            front: r##"<path d="M27 50c-2-26 15-38 33-38s35 12 33 38z" fill="#E4433B"/><path d="M54 12h12l3 38H51z" fill="#FBF4E6"/><rect x="25" y="45" width="70" height="8" rx="4" fill="#A92B2B"/><rect x="34" y="27" width="24" height="15" rx="7" fill="#1B2350"/><rect x="62" y="27" width="24" height="15" rx="7" fill="#1B2350"/><path d="M39 32l7-2M67 32l7-2" stroke="#7FD1CB" stroke-width="3" stroke-linecap="round"/>"##,
        },
        // Nine years old, two bunches and a diving mask she never takes off.
        Who::Lia => Look {
            back: "#D8EBB9",
            skin: "#D39A6D",
            shade: "#B87E53",
            brow: "#3B2622",
            behind: r##"<circle cx="20" cy="50" r="14" fill="#3B2622"/><circle cx="100" cy="50" r="14" fill="#3B2622"/><circle cx="31" cy="44" r="5" fill="#FF6B4A"/><circle cx="89" cy="44" r="5" fill="#FF6B4A"/><path d="M22 124c0-24 15-34 38-34s38 10 38 34z" fill="#1FA6A0"/><path d="M24 108h72M22 118h76" stroke="#FBF4E6" stroke-width="5"/><rect x="51" y="76" width="18" height="18" rx="8" fill="#B87E53"/>"##,
            front: r##"<path d="M30 52c-1-23 13-33 30-33s31 10 30 33c-7-9-17-13-30-13s-23 4-30 13z" fill="#4A302A"/><path d="M28 36h64" stroke="#FF6B4A" stroke-width="5"/><rect x="36" y="22" width="48" height="19" rx="9" fill="#FF6B4A"/><rect x="40" y="26" width="40" height="11" rx="5" fill="#A8E4E0"/><path d="M46 33l6-5" stroke="#FFFFFF" stroke-width="3" stroke-linecap="round"/>"##,
        },
        // The driver: peaked cap, grey moustache, a watch he does not trust.
        Who::Nuno => Look {
            back: "#CBD5F3",
            skin: "#DDA67A",
            shade: "#C2875A",
            brow: "#8D8A94",
            behind: r##"<circle cx="60" cy="54" r="32" fill="#8D8A94"/><path d="M12 124c0-26 19-37 48-37s48 11 48 37z" fill="#2F4A9E"/><path d="M47 88l13 14 13-14 6 7-19 20-19-20z" fill="#FBF4E6"/><path d="M56 100h8l3 22H53z" fill="#E4433B"/><rect x="50" y="74" width="20" height="18" rx="8" fill="#C2875A"/>"##,
            front: r##"<path d="M41 69c6-8 14-7 19-2 5-5 13-6 19 2-6 6-14 6-19 2-5 4-13 4-19-2z" fill="#8D8A94"/><path d="M26 36c2-20 18-24 34-24s32 4 34 24z" fill="#1B2350"/><rect x="27" y="32" width="66" height="10" rx="3" fill="#FFC247"/><path d="M29 42h62c-6 8-18 10-31 10s-25-2-31-10z" fill="#141A3C"/><circle cx="60" cy="24" r="5" fill="#FFC247"/>"##,
        },
        // The fishmonger tenor: bandana, earring, chest out.
        Who::Teo => Look {
            back: "#FFE7AE",
            skin: "#875539",
            shade: "#6E4129",
            brow: "#1E1414",
            behind: r##"<path d="M8 124c0-28 22-38 52-38s52 10 52 38z" fill="#5CB8D6"/><path d="M36 90h48l8 34H28z" fill="#FBF4E6"/><path d="M52 108c5-6 13-6 18 0-5 6-13 6-18 0zM50 108l-7-5v10z" fill="#1FA6A0"/><rect x="48" y="72" width="24" height="20" rx="8" fill="#6E4129"/>"##,
            front: r##"<path d="M28 46c0-22 14-31 32-31s32 9 32 31c-18-8-46-8-64 0z" fill="#1FA6A0"/><path d="M90 40l16-3-5 10 6 8-17-6z" fill="#178580"/><circle cx="44" cy="28" r="3" fill="#FBF4E6"/><circle cx="60" cy="24" r="3" fill="#FBF4E6"/><circle cx="76" cy="28" r="3" fill="#FBF4E6"/><circle cx="29" cy="67" r="4" fill="none" stroke="#FFC247" stroke-width="3"/><path d="M56 82h8l-4 6z" fill="#1E1414"/>"##,
        },
        // The player: a borrowed coral hoodie and wet hair.
        Who::You => Look {
            back: "#DCE3EC",
            skin: "#E0AC84",
            shade: "#C68E66",
            brow: "#3A2F4A",
            behind: r##"<path d="M22 62c-4-34 14-48 38-48s42 14 38 48c-2 20-16 32-38 32S24 82 22 62z" fill="#E2553A"/><path d="M14 124c0-26 18-36 46-36s46 10 46 36z" fill="#FF6B4A"/><path d="M50 98v18M70 98v18" stroke="#FBF4E6" stroke-width="3" stroke-linecap="round"/><rect x="50" y="74" width="20" height="18" rx="8" fill="#C68E66"/>"##,
            front: r##"<path d="M30 54c-2-20 10-32 30-32s32 12 30 32c-3-7-5-12-9-15-3 4-6 4-8 0-4 5-8 5-11 0-4 5-9 5-12 0-5 3-12 5-20 15z" fill="#3A2F4A"/>"##,
        },
    }
}

fn face(look: &Look, mood: Mood) -> String {
    let (skin, shade, brow) = (look.skin, look.shade, look.brow);
    let (lift, eyes) = match mood {
        Mood::Calm => {
            (0, r##"<circle cx="48" cy="57" r="3.6" fill="#1B1A2E"/><circle cx="72" cy="57" r="3.6" fill="#1B1A2E"/>"##)
        }
        Mood::Glad => (
            -1,
            r##"<path d="M43 58c2-5 8-5 10 0M67 58c2-5 8-5 10 0" stroke="#1B1A2E" stroke-width="3.2" fill="none" stroke-linecap="round"/>"##,
        ),
        Mood::Wow => (
            -4,
            r##"<circle cx="48" cy="57" r="6" fill="#FFF"/><circle cx="72" cy="57" r="6" fill="#FFF"/><circle cx="48" cy="57" r="3.2" fill="#1B1A2E"/><circle cx="72" cy="57" r="3.2" fill="#1B1A2E"/>"##,
        ),
    };
    let brows = 49 + lift;
    format!(
        r##"<circle cx="30" cy="58" r="6" fill="{shade}"/><circle cx="90" cy="58" r="6" fill="{shade}"/>
<rect x="30" y="24" width="60" height="62" rx="29" fill="{skin}"/><circle cx="41" cy="68" r="5" fill="#FF6B4A" opacity=".22"/><circle cx="79" cy="68" r="5" fill="#FF6B4A" opacity=".22"/>
{eyes}<path d="M43 {brows}c3-2 7-2 10 0M67 {brows}c3-2 7-2 10 0" stroke="{brow}" stroke-width="3" fill="none" stroke-linecap="round"/>
<path d="M58 60c-2 4-2 6 2 6" stroke="{shade}" stroke-width="3" fill="none" stroke-linecap="round"/>"##
    )
}

fn mouth(mood: Mood) -> &'static str {
    match mood {
        Mood::Calm => {
            r##"<path d="M52 75c5 3 11 3 16 0" stroke="#7A2E2A" stroke-width="3.2" fill="none" stroke-linecap="round"/>"##
        }
        Mood::Glad => {
            r##"<path d="M49 72h22c0 9-5 12-11 12s-11-3-11-12z" fill="#7A2E2A"/><path d="M52 72h16v3H52z" fill="#FFF"/>"##
        }
        Mood::Wow => r##"<ellipse cx="60" cy="77" rx="5" ry="6.500" fill="#7A2E2A"/>"##,
    }
}

/// A portrait in a round frame.
#[component]
pub fn Portrait(who: Who, #[props(default = Mood::Calm)] mood: Mood, #[props(default)] class: &'static str) -> Element {
    let look = look(who);
    let art = format!("{}{}{}{}", look.behind, face(&look, mood), look.front, mouth(mood));
    rsx! {
        svg {
            class: "portrait {class}", view_box: "0 0 120 120", role: "img", "aria-label": name(who),
            style: "background:{look.back}",
            g { dangerous_inner_html: art }
        }
    }
}

const CRAB: &str = r##"<g class="crab-legs" stroke="#C7412A" stroke-width="5" stroke-linecap="round" fill="none"><path d="M30 66l-14 8M32 74l-10 12M90 66l14 8M88 74l10 12"/></g>
<path d="M28 44c-14-2-20-12-16-24 5 4 7 5 12 4-1-5 1-9 5-12 7 10 7 20-1 32zM92 44c14-2 20-12 16-24-5 4-7 5-12 4 1-5-1-9-5-12-7 10-7 20 1 32z" fill="#FF6B4A"/><path d="M34 52L26 40M86 52l8-12" stroke="#E2553A" stroke-width="7" stroke-linecap="round"/>
<ellipse cx="60" cy="64" rx="34" ry="24" fill="#FF6B4A"/><path d="M28 70c6 20 58 20 64 0-10 8-54 8-64 0z" fill="#E2553A"/><path d="M48 44V32M72 44V32" stroke="#E2553A" stroke-width="5" stroke-linecap="round"/><circle cx="48" cy="29" r="8" fill="#FFF"/><circle cx="72" cy="29" r="8" fill="#FFF"/><circle cx="50" cy="30" r="3.800" fill="#1B1A2E"/><circle cx="70" cy="30" r="3.800" fill="#1B1A2E"/><path d="M53 65c4 4 10 4 14 0" stroke="#7A2E2A" stroke-width="3.500" fill="none" stroke-linecap="round"/><circle cx="42" cy="58" r="3" fill="#FFB49F"/><circle cx="78" cy="58" r="3" fill="#FFB49F"/>"##;

#[component]
pub fn Nipper(#[props(default)] class: &'static str) -> Element {
    rsx! {
        svg { class: "nipper {class}", view_box: "0 0 120 100", "aria-hidden": "true", g { dangerous_inner_html: CRAB } }
    }
}
