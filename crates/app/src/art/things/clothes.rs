// SPDX-License-Identifier: Apache-2.0
//! What people wear and carry.

pub fn art(id: &str) -> Option<&'static str> {
    Some(match id {
        "shirt" => {
            r##"<path d="M17 10L5 19 2 47l9 2 5-22zM47 10l12 9 3 28-9 2-5-22z" fill="#6E8FE0"/><path d="M53 30l-5-3-1-17 12 9 3 28-9 2z" fill="#4C6BC8"/><path d="M15 11l12-6h10l12 6v46c0 2-1 3-3 3H18c-2 0-3-1-3-3z" fill="#8FAAEE"/><path d="M40 7l9 4v46c0 2-1 3-3 3h-9c4-14 5-34 3-53z" fill="#6E8FE0"/><path d="M25 4h14l-7 9z" fill="#2F4A9E"/><path d="M25 3l7 11-9 7-4-13zM39 3l-7 11 9 7 4-13z" fill="#E7ECFB"/><path d="M32 15v45" stroke="#4C6BC8" stroke-width="2"/><path d="M34 24h.1M34 33h.1M34 42h.1M34 51h.1" stroke="#FFF" stroke-width="4" stroke-linecap="round"/><path d="M19 27h9v9l-4.500 3-4.500-3z" fill="#6E8FE0"/><path d="M2 43l10 2-1 5-9-2zM62 43l-10 2 1 5 9-2z" fill="#E7ECFB"/>"##
        }
        "t-shirt" => {
            r##"<path d="M22 7L8 13 1 30l12 6 4-6v26c0 2 1 3 3 3h24c2 0 3-1 3-3V30l4 6 12-6-7-17-14-6c-3 6-17 6-20 0z" fill="#FFC247"/><path d="M42 7l14 6 7 17-12 6-4-6v26c0 2-1 3-3 3h-8c4-16 6-34 6-52z" fill="#E8A41F"/><path d="M22 7h20c-3 9-17 9-20 0z" fill="#B97A0C"/><path d="M24 25l8 5 8-5-1 9 5 7-9 1-3 8-3-8-9-1 5-7z" fill="#FF6B4A"/>"##
        }
        "trousers" => {
            r##"<path d="M16 5h32l5 53c0 2-1 2-2 2H38l-6-33-6 33H13c-1 0-2 0-2-2z" fill="#4C6BC8"/><path d="M41 5h7l5 53c0 2-1 2-2 2h-7c1-20 0-38-3-55z" fill="#2F4A9E"/><path d="M16 4h32l1 8H15z" fill="#2F4A9E"/><path d="M18 14c0 4-1 7-4 8M46 14c0 4 1 7 4 8" stroke="#8FAAEE" stroke-width="2.500" fill="none"/><path d="M32 12v13" stroke="#2F4A9E" stroke-width="3"/><circle cx="32" cy="8" r="2.500" fill="#FFC247"/><path d="M11 53h16l-1 7H13c-1 0-2 0-2-2zM53 53H37l1 7h13c1 0 2 0 2-2z" fill="#8FAAEE"/>"##
        }
        "skirt" => {
            r##"<path d="M19 11h26l16 41c-9 7-49 7-58 0z" fill="#9A55B2"/><path d="M39 11h6l16 41c-3 2-8 4-14 4z" fill="#7A3E8E"/><path d="M24 15L15 54M32 15v38M40 15l9 39" stroke="#7A3E8E" stroke-width="3" stroke-linecap="round"/><path d="M18 6h28v8H18z" fill="#FFC247"/><path d="M40 6h6v8h-6z" fill="#E8A41F"/><path d="M5 47c12 6 42 6 54 0l2 5c-9 7-49 7-58 0z" fill="#D9A6E8"/>"##
        }
        "dress" => {
            r##"<path d="M22 4l2 9h16l2-9h5l1 16-6 10 13 26c-8 5-38 5-46 0l13-26-6-10 1-16z" fill="#FF6B4A"/><path d="M42 4h5l1 16-6 10 13 26c-3 2-9 3-15 4 0-16-3-28-6-31 5-5 6-9 6-16z" fill="#E2553A"/><path d="M22 28h20v5H22z" fill="#FFC247"/><circle cx="21" cy="47" r="3" fill="#FBF4E6"/><circle cx="32" cy="42" r="3" fill="#FBF4E6"/><circle cx="43" cy="48" r="3" fill="#FBF4E6"/><circle cx="31" cy="53" r="3" fill="#FBF4E6"/><path d="M25 14c3 4 11 4 14 0" stroke="#FBF4E6" stroke-width="2.500" fill="none"/>"##
        }
        "shoe" => {
            r##"<path d="M5 18c5 3 12 3 18-3l12 14c6 6 14 6 20 9 5 2 7 6 6 11H4c-1-11-1-21 1-31z" fill="#B0622F"/><path d="M4 36c14 8 34 8 57 7v6H4z" fill="#8A4720"/><path d="M5 18c5 3 12 3 18-3l4 5c-6 6-15 7-23 5z" fill="#6E3617"/><path d="M42 34c-1 6 0 10 3 14h16c1-5-1-9-6-11-4-2-9-2-13-3z" fill="#D08247"/><path d="M4 48h57v5c0 2-1 3-3 3H26l-2-3v3H6c-1 0-2-1-2-2z" fill="#3E2216"/><path d="M4 48h57v2H4z" fill="#F0D3A8"/><path d="M23 30l7-6M28 35l7-6M34 39l6-6" stroke="#FBF4E6" stroke-width="3" stroke-linecap="round"/>"##
        }
        "coat" => {
            r##"<path d="M18 8L6 16 3 50l8 1 6-20zM46 8l12 8 3 34-8 1-6-20z" fill="#B97A3E"/><path d="M50 26l-4-18 12 8 3 34-8 1z" fill="#93592A"/><path d="M16 9l10-5h12l10 5 5 50c-10 3-32 3-42 0z" fill="#D9A262"/><path d="M42 6l6 3 5 50c-6 2-12 2-18 2z" fill="#B97A3E"/><path d="M26 4h12l-6 18z" fill="#2F4A9E"/><path d="M26 3l6 20-13-3-1-9zM38 3l-6 20 13-3 1-9z" fill="#93592A"/><path d="M32 23v38" stroke="#93592A" stroke-width="2.500"/><path d="M14 35h36l1 6H13z" fill="#7A4520"/><path d="M28 33h8v10h-8z" fill="#FFC247"/><path d="M26 28h.1M38 28h.1M26 49h.1M38 49h.1" stroke="#5A3010" stroke-width="5" stroke-linecap="round"/>"##
        }
        "hat" => {
            r##"<ellipse cx="32" cy="45" rx="29" ry="11" fill="#E8B75A"/><path d="M61 45c0 6-13 11-29 11S3 51 3 45c10 7 48 7 58 0z" fill="#C48F33"/><path d="M14 43c0-20 5-32 18-32s18 12 18 32c-8 5-28 5-36 0z" fill="#FFD983"/><path d="M38 12c8 4 12 14 12 31-3 2-8 3-13 4 5-10 5-24 1-35z" fill="#E8B75A"/><path d="M14 34c9 5 27 5 36 0v9c-8 5-28 5-36 0z" fill="#E2553A"/><path d="M46 37l10-3-2 6 4 6-12-3z" fill="#FF6B4A"/>"##
        }
        "sock" => {
            r##"<path d="M22 6h22v26c0 5-2 8-6 11L24 56c-6 5-15 3-18-4-2-5 0-9 4-12l9-7c2-2 3-4 3-7z" fill="#1FA6A0"/><path d="M37 6h7v26c0 5-2 8-6 11L24 56c-4 3-9 4-13 2 14-6 26-14 26-30z" fill="#178580"/><path d="M22 15h22v5H22zM22 25h22v5H22z" fill="#FBF4E6"/><path d="M20 4h26v8H20z" fill="#FF6B4A"/><path d="M40 4h6v8h-6z" fill="#E2553A"/><path d="M12 38c7 2 11 8 11 18-6 5-14 3-17-4-2-5 0-9 6-14z" fill="#FF6B4A"/><path d="M44 31c0 5-2 9-6 12-5-3-7-7-6-12z" fill="#FF6B4A"/>"##
        }
        "jumper" => {
            r##"<path d="M17 11L6 19 2 50h10l5-20zM47 11l11 8 4 31H52l-5-20z" fill="#C93A2E"/><path d="M50 28l-3-17 11 8 4 31H52z" fill="#A3281F"/><path d="M15 12l11-4h12l11 4v43H15z" fill="#E4433B"/><path d="M42 9l7 3v43H36c5-14 7-30 6-46z" fill="#C93A2E"/><path d="M23 4c0-2 18-2 18 0v9c-4 4-14 4-18 0z" fill="#FFB9A3"/><path d="M28 4v11M32 4v12M36 4v11" stroke="#E2553A" stroke-width="2"/><path d="M15 25h34v14H15z" fill="#FBF4E6"/><path d="M15 34l6-6 5 6 6-6 6 6 5-6 6 6" stroke="#2F4A9E" stroke-width="3.500" fill="none"/><path d="M15 54h34v6H15zM1 49h12v6H1zM51 49h12v6H51z" fill="#FFB9A3"/><path d="M21 54v6M27 54v6M33 54v6M39 54v6M45 54v6M5 49v6M9 49v6M55 49v6M59 49v6" stroke="#E2553A" stroke-width="2"/>"##
        }
        "umbrella" => {
            r##"<path d="M32 8v44c0 8-12 8-12 0" stroke="#8A5A3B" stroke-width="4.500" fill="none" stroke-linecap="round"/><path d="M32 3v5" stroke="#8A5A3B" stroke-width="4" stroke-linecap="round"/><path d="M3 34C3 17 16 7 32 7s29 10 29 27c-4-5-10-5-14 0-4-5-11-5-15 0-4-5-11-5-15 0-4-5-10-5-14 0z" fill="#FF6B4A"/><path d="M32 7c-9 6-15 15-15 27 4-5 11-5 15 0 4-5 11-5 15 0 0-12-6-21-15-27z" fill="#FFC247"/><path d="M32 7v27c4-5 11-5 15 0 0-12-6-21-15-27z" fill="#E8A41F"/><path d="M32 7c16 0 29 10 29 27-4-5-10-5-14 0 0-12-6-21-15-27z" fill="#E2553A"/>"##
        }
        "boot" => {
            r##"<path d="M16 6h24v27c0 5 5 6 12 8 6 2 9 6 9 12H16z" fill="#FFC247"/><path d="M33 6h7v27c0 5 5 6 12 8 6 2 9 6 9 12H40c-6-14-8-30-7-47z" fill="#E8A41F"/><path d="M14 4h28v8H14z" fill="#FF6B4A"/><path d="M34 4h8v8h-8z" fill="#E2553A"/><path d="M14 52h48v5c0 2-1 3-3 3H34v-3h-6v3H17c-2 0-3-1-3-3z" fill="#FF6B4A"/><path d="M14 52h48v2H14z" fill="#E2553A"/><path d="M22 17v22" stroke="#FFE6A8" stroke-width="4" stroke-linecap="round"/>"##
        }
        "glasses" => {
            r##"<path d="M6 28L14 12M58 28L50 12" stroke="#E2553A" stroke-width="5" stroke-linecap="round"/><path d="M27 32c2-4 8-4 10 0" stroke="#FF6B4A" stroke-width="5" fill="none"/><circle cx="17" cy="36" r="12" fill="#BFE6F2"/><circle cx="47" cy="36" r="12" fill="#BFE6F2"/><path d="M11 40l9-11M41 40l9-11" stroke="#FFF" stroke-width="4" stroke-linecap="round"/><circle cx="17" cy="36" r="12" stroke="#FF6B4A" stroke-width="5" fill="none"/><circle cx="47" cy="36" r="12" stroke="#FF6B4A" stroke-width="5" fill="none"/>"##
        }
        "suitcase" => {
            r##"<path d="M23 16V9c0-2 1-3 3-3h12c2 0 3 1 3 3v7" stroke="#8A5A3B" stroke-width="5" fill="none"/><rect x="4" y="15" width="56" height="42" rx="6" fill="#1FA6A0"/><path d="M48 15h6c3 0 6 3 6 6v30c0 3-3 6-6 6h-6z" fill="#178580"/><path d="M13 15h7v42h-7zM44 15h7v42h-7z" fill="#B9814F"/><path d="M12 25h9v7h-9zM43 25h9v7h-9z" fill="#FFC247"/><g transform="rotate(-10 32 42)"><path d="M24 35h16v13H24z" fill="#FBF4E6"/><path d="M26 45l5-7 3 4 2-2 3 5z" fill="#FF6B4A"/></g><path d="M8 57h8v4H8zM48 57h8v4h-8z" fill="#9C96AC"/>"##
        }
        _ => return None,
    })
}
