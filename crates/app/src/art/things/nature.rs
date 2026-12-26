// SPDX-License-Identifier: Apache-2.0
//! Weather, land, animals and the sea.

pub fn art(id: &str) -> Option<&'static str> {
    Some(match id {
        "crab" => {
            r##"<path d="M12 40l-7 4M13 45l-5 7M52 40l7 4M51 45l5 7" stroke="#C7412A" stroke-width="3" stroke-linecap="round"/><path d="M15 26C6 25 3 18 5 11c3 3 5 3 7 2 0-3 1-5 3-6 4 6 4 12 0 19zM49 26c9-1 12-8 10-15-3 3-5 3-7 2 0-3-1-5-3-6-4 6-4 12 0 19z" fill="#FF6B4A"/><ellipse cx="32" cy="38" rx="20" ry="14" fill="#FF6B4A"/><path d="M13 42c4 12 34 12 38 0-6 4-32 4-38 0z" fill="#E2553A"/><path d="M26 26v-6M38 26v-6" stroke="#E2553A" stroke-width="3"/><circle cx="26" cy="18" r="4.500" fill="#FFF"/><circle cx="38" cy="18" r="4.500" fill="#FFF"/><circle cx="27" cy="18.500" r="2" fill="#1B1A2E"/><circle cx="37" cy="18.500" r="2" fill="#1B1A2E"/>"##
        }
        "shell" => {
            r##"<path d="M32 56C16 50 7 38 7 25 11 14 20 8 32 8s21 6 25 17c0 13-9 25-25 31z" fill="#FFB9A3"/><path d="M32 56V9M32 56L18 13M32 56L46 13M32 56L8 28M32 56l24-28" stroke="#E98468" stroke-width="2.500"/><path d="M24 51h16l4 7H20z" fill="#E98468"/>"##
        }
        "sun" => {
            r##"<path d="M32 2l5 10H27zM32 62l5-10H27zM2 32l10-5v10zM62 32l-10-5v10zM11 11l11 4-7 7zM53 11l-4 11-7-7zM11 53l4-11 7 7zM53 53l-11-4 7-7z" fill="#FF8A2B"/><circle cx="32" cy="32" r="17" fill="#FFC247"/><path d="M40 17a17 17 0 0 1-17 29c14 1 23-14 17-29z" fill="#E8A41F"/><path d="M22 31c0-4 2-7 6-8" stroke="#FFF1C2" stroke-width="4" fill="none" stroke-linecap="round"/>"##
        }
        "cloud" => {
            r##"<path d="M16 51C7 51 3 46 3 39s6-12 13-11c2-9 9-15 18-15 10 0 16 6 17 15 6 0 11 5 11 11 0 7-5 12-12 12z" fill="#A9C0F2"/><path d="M41 15c6 2 9 7 10 13 6 0 11 5 11 11 0 7-5 12-12 12H26c18-2 24-20 15-36z" fill="#86A3E3"/><path d="M12 36c2-2 5-2 7-1M24 23c2-3 5-4 9-4" stroke="#FFF" stroke-width="4" fill="none" stroke-linecap="round"/>"##
        }
        "rain" => {
            r##"<path d="M16 35C8 35 4 31 4 25s5-10 12-10C18 7 25 2 33 2c9 0 15 5 16 13 6 0 11 4 11 10s-5 10-11 10z" fill="#A9B4CF"/><path d="M40 3c5 2 8 7 9 12 6 0 11 4 11 10s-5 10-11 10H26c15-2 21-17 14-32z" fill="#828FB3"/><path d="M14 40c3 5 5 6 5 9a5 5 0 0 1-10 0c0-3 2-4 5-9zM32 38c3 5 5 6 5 9a5 5 0 0 1-10 0c0-3 2-4 5-9zM50 40c3 5 5 6 5 9a5 5 0 0 1-10 0c0-3 2-4 5-9zM23 50c3 4 4 5 4 8a4 4 0 0 1-8 0c0-3 1-4 4-8zM41 50c3 4 4 5 4 8a4 4 0 0 1-8 0c0-3 1-4 4-8z" fill="#3FA4E0"/>"##
        }
        "snow" => {
            r##"<path d="M16 31C8 31 4 27 4 22s5-9 12-9C18 6 25 1 33 1c9 0 15 5 16 12 6 0 11 4 11 9s-5 9-11 9z" fill="#A9B4CF"/><path d="M40 2c5 2 8 6 9 11 6 0 11 4 11 9s-5 9-11 9H26c15-2 21-15 14-29z" fill="#828FB3"/><path d="M15 34v14M9 37.500l12 7M21 37.500l-12 7M49 34v14M43 37.500l12 7M55 37.500l-12 7M32 45v16M25 49l14 8M39 49l-14 8" stroke="#7CC4EA" stroke-width="3.500" stroke-linecap="round"/><circle cx="32" cy="38" r="2.500" fill="#7CC4EA"/><circle cx="14" cy="56" r="2.500" fill="#7CC4EA"/><circle cx="50" cy="56" r="2.500" fill="#7CC4EA"/>"##
        }
        "storm" => {
            r##"<path d="M16 37C8 37 3 32 3 26s5-10 12-10C17 8 24 3 33 3c9 0 15 5 17 13 7 0 11 4 11 10s-5 11-12 11z" fill="#6B6F9E"/><path d="M41 4c5 2 8 7 9 12 7 0 11 4 11 10s-5 11-12 11H26c16-2 22-18 15-33z" fill="#4A4E7C"/><path d="M37 26L21 46h9l-4 16 19-23H35l6-13z" fill="#FFC247"/><path d="M41 26l-6 13h10L26 62l9-19h-5z" fill="#E8A41F"/><path d="M14 42l-4 11M54 42l-4 11M20 51l-3 8M58 51l-3 8" stroke="#3FA4E0" stroke-width="4" stroke-linecap="round"/>"##
        }
        "wave" => {
            r##"<path d="M2 58c6-4 8-14 10-24C16 14 30 4 44 7c11 2 17 11 15 20-3-6-9-8-14-6-8 3-8 14 0 19 5 3 11 3 17 1v17z" fill="#1FA6A0"/><path d="M2 58c10-6 10-16 15-26 5-9 13-15 22-15-7 7-9 16-4 24 6 9 17 10 27 7v10z" fill="#178580"/><path d="M12 34C16 14 30 4 44 7c11 2 17 11 15 20 3 1 2 5-1 5s-4-2-3-5c-1 2-6 2-6-1-3 2-6 0-5-3-3 1-6-1-4-4-5 0-7-3-5-6-8 2-16 8-23 21z" fill="#CDEDF5"/><path d="M4 56c8 3 12-3 20 0s12-3 20 0 12-2 18 0v5H2z" fill="#7FD1CB"/><circle cx="59" cy="38" r="2" fill="#7FD1CB"/><circle cx="50" cy="34" r="2" fill="#7FD1CB"/>"##
        }
        "dog" => {
            r##"<path d="M15 24C15 10 22 4 32 4s17 6 17 20v14c0 13-7 22-17 22s-17-9-17-22z" fill="#C98F55"/><path d="M38 5c8 2 11 9 11 19v14c0 13-7 22-17 22 12-12 14-38 6-55z" fill="#A86E3A"/><path d="M28 4h8c3 9 2 18 6 26H22c4-8 3-17 6-26z" fill="#FFF1DC"/><path d="M17 12C8 8 3 16 3 26c0 9 3 16 7 16 6 0 8-12 8-20zM47 12c9-4 14 4 14 14 0 9-3 16-7 16-6 0-8-12-8-20z" fill="#6B4229"/><path d="M20 42c0-8 5-12 12-12s12 4 12 12-5 13-12 13-12-5-12-13z" fill="#FFF1DC"/><path d="M27 47h10v8c0 7-10 7-10 0z" fill="#FF6B7F"/><path d="M32 38v7M23 44c2 4 7 4 9 1 2 3 7 3 9-1" stroke="#3E2216" stroke-width="2.500" fill="none" stroke-linecap="round"/><path d="M26 33c0-4 12-4 12 0 0 3-4 6-6 6s-6-3-6-6z" fill="#2B1A14"/><circle cx="23" cy="25" r="3" fill="#1B1A2E"/><circle cx="41" cy="25" r="3" fill="#1B1A2E"/>"##
        }
        "cat" => {
            r##"<path d="M8 4l18 11h12L56 4c3 11 4 20 4 30 0 16-12 26-28 26S4 50 4 34C4 24 5 15 8 4z" fill="#8D8AA6"/><path d="M44 11L56 4c3 11 4 20 4 30 0 16-12 26-28 26 18-10 20-32 12-49z" fill="#6E6A8A"/><path d="M11 11l9 7-10 8zM53 11l-9 7 10 8z" fill="#FF9DB4"/><path d="M26 15h3v8h-3zM35 15h3v8h-3zM31 14h2v11h-2z" fill="#57537A"/><ellipse cx="20" cy="33" rx="6" ry="7" fill="#C9E86B"/><ellipse cx="44" cy="33" rx="6" ry="7" fill="#C9E86B"/><path d="M20 27c3 4 3 8 0 12-3-4-3-8 0-12zM44 27c3 4 3 8 0 12-3-4-3-8 0-12z" fill="#1B1A2E"/><path d="M19 48c0-6 7-8 13-5 6-3 13-1 13 5s-7 9-13 7c-6 2-13-1-13-7z" fill="#E9E6F0"/><path d="M28 41h8l-4 5z" fill="#FF7F92"/><path d="M32 46c0 4-5 5-7 3M32 46c0 4 5 5 7 3" stroke="#1B1A2E" stroke-width="2" fill="none" stroke-linecap="round"/><path d="M13 45L1 42M13 50L2 52M51 45l12-3M51 50l11 2" stroke="#C9C3D3" stroke-width="2" stroke-linecap="round"/>"##
        }
        "horse" => {
            r##"<path d="M27 6c-9 3-15 11-17 22L4 62h18c2-14 8-22 16-28z" fill="#6B3A22"/><path d="M30 10L33 1l7 9c6 4 10 11 13 18l8 13c2 4 0 9-5 10-4 1-7-1-9-4l-8-5c-3 8-2 13 2 20H14c0-18 2-40 16-52z" fill="#B5703A"/><path d="M40 10c6 4 10 11 13 18l8 13c2 4 0 9-5 10-4 1-7-1-9-4 2-14-3-27-7-37z" fill="#94562A"/><path d="M35 2l-3 10c-10 6-14 18-15 28-5 4-8 13-8 22H4c-1-26 6-48 23-56z" fill="#4A2413"/><path d="M32 10c6 0 9 4 8 9-3-3-7-3-11-1z" fill="#4A2413"/><path d="M42 21l10 21" stroke="#FFF1DC" stroke-width="4" stroke-linecap="round"/><circle cx="38" cy="25" r="2.800" fill="#1B1A2E"/><circle cx="56" cy="42" r="1.800" fill="#3E2216"/><path d="M48 47c2-1 4-1 6 0" stroke="#4A2413" stroke-width="2.500" fill="none" stroke-linecap="round"/>"##
        }
        "bird" => {
            r##"<path d="M27 50v10M36 50v10M22 61h8M32 61h8" stroke="#E8A41F" stroke-width="3" stroke-linecap="round"/><path d="M10 36L1 52c8 2 14 0 19-5z" fill="#2F4A9E"/><path d="M50 18l12 4-12 5z" fill="#FFC247"/><path d="M50 22h12l-12 5z" fill="#E8A41F"/><path d="M38 5c8 0 14 6 14 14 0 4-1 7-1 12 0 13-9 21-21 21-14 0-22-8-22-20 6 3 12 2 15-4 2-3 1-7 1-10 1-8 7-13 14-13z" fill="#4C8FD9"/><path d="M51 25v6c0 13-9 21-21 21-6 0-11-2-15-5 16 0 21-19 36-22z" fill="#FF6B4A"/><path d="M12 32c4-6 13-9 22-6-1 12-10 18-20 16-3-3-4-6-2-10z" fill="#2F4A9E"/><path d="M18 34c4 1 8 0 11-3" stroke="#8FAAEE" stroke-width="2.500" fill="none" stroke-linecap="round"/><circle cx="41" cy="17" r="4" fill="#FFF"/><circle cx="42" cy="17" r="2.200" fill="#1B1A2E"/>"##
        }
        "cow" => {
            r##"<path d="M17 14C8 14 7 8 9 2c3 4 7 5 12 6zM47 14c9 0 10-6 8-12-3 4-7 5-12 6z" fill="#E8C48E"/><path d="M15 17C8 13 2 16 1 21c4 6 10 7 15 4zM49 17c7-4 13-1 14 4-4 6-10 7-15 4z" fill="#6B4229"/><path d="M14 18c0-8 8-12 18-12s18 4 18 12c0 12-3 20-5 28H19c-2-8-5-16-5-28z" fill="#EFE8E2"/><path d="M40 7c6 2 10 6 10 11 0 12-3 20-5 28h-8c5-12 7-26 3-39z" fill="#D3C7C2"/><path d="M14 18c0-7 6-11 14-12 3 10 0 22-10 26-2-5-4-9-4-14zM46 9c3 2 4 5 4 9 0 5-1 9-2 13-7-3-8-15-2-22z" fill="#6B4229"/><circle cx="23" cy="25" r="3.200" fill="#1B1A2E"/><circle cx="41" cy="25" r="3.200" fill="#1B1A2E"/><circle cx="22" cy="24" r="1" fill="#FFF"/><circle cx="40" cy="24" r="1" fill="#FFF"/><ellipse cx="32" cy="48" rx="18" ry="13" fill="#FFB0B8"/><path d="M42 37c5 2 8 6 8 11 0 7-8 13-18 13 10-4 14-14 10-24z" fill="#F08E9A"/><ellipse cx="25" cy="45" rx="3" ry="4" fill="#A84C5C"/><ellipse cx="39" cy="45" rx="3" ry="4" fill="#A84C5C"/><path d="M26 54c4 3 8 3 12 0" stroke="#A84C5C" stroke-width="2.500" fill="none" stroke-linecap="round"/>"##
        }
        "sheep" => {
            r##"<path d="M22 46v14M31 48v12M44 46v14M51 44v16" stroke="#4A3F58" stroke-width="5"/><path d="M17 23c0-8 9-12 15-8 5-6 15-5 18 1 7-1 12 6 9 12 5 5 3 14-4 15-3 7-13 8-17 3-6 5-15 3-17-3-8 0-11-12-4-20z" fill="#EFEAF6"/><path d="M50 16c7-1 12 6 9 12 5 5 3 14-4 15-3 7-13 8-17 3 14 0 20-16 12-30z" fill="#C9C3D3"/><path d="M34 26c3-4 8-2 8 2M42 36c4-3 8 0 7 4M27 38c3-3 7-2 8 1" stroke="#C9C3D3" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M25 24c4-1 8 1 9 4-3 3-8 2-11-1z" fill="#6B5D7E"/><path d="M4 28c0-6 5-10 11-10s11 4 11 10c0 9-4 17-11 17S4 37 4 28z" fill="#4A3F58"/><path d="M4 23c0-8 7-11 12-10 6 0 11 4 10 10-3 3-7 3-9 0-3 4-7 4-9 1-1 1-3 1-4-1z" fill="#EFEAF6"/><circle cx="10.500" cy="30" r="2.500" fill="#FFF"/><circle cx="19.500" cy="30" r="2.500" fill="#FFF"/><circle cx="10.500" cy="30.500" r="1.200" fill="#1B1A2E"/><circle cx="19.500" cy="30.500" r="1.200" fill="#1B1A2E"/><path d="M13 39h4" stroke="#FF9DB4" stroke-width="3" stroke-linecap="round"/>"##
        }
        "flower" => {
            r##"<path d="M32 30v31" stroke="#4F8A3A" stroke-width="4.500" stroke-linecap="round"/><path d="M32 54c-3-10-12-13-20-10 3 9 12 13 20 10zM32 48c2-8 11-12 19-8-3 8-11 11-19 8z" fill="#6FAF4F"/><g fill="#FF6B4A"><circle cx="32" cy="11" r="9"/><circle cx="43" cy="19" r="9"/><circle cx="39" cy="32" r="9"/><circle cx="25" cy="32" r="9"/><circle cx="21" cy="19" r="9"/></g><path d="M36 3a9 9 0 0 1 5 7 9 9 0 0 1 7 16c0 9-6 16-15 14l-1-17z" fill="#E2553A"/><circle cx="32" cy="22" r="7.500" fill="#FFC247"/><path d="M36 16a7.500 7.500 0 0 1-7 13c6-2 8-7 7-13z" fill="#E8A41F"/>"##
        }
        "mountain" => {
            r##"<path d="M30 54L47 20l16 34z" fill="#6A7AA8"/><path d="M47 20l16 34H50z" fill="#4F5E8C"/><path d="M47 20l7 14-4-2-3 4-4-3-3 1z" fill="#EAF0FC"/><path d="M1 57L26 6l26 51z" fill="#8C9CCB"/><path d="M26 6l26 51H32c0-20-1-36-6-51z" fill="#6A7AA8"/><path d="M26 6l11 22-6-3-4 6-5-5-7 3z" fill="#EAF0FC"/><path d="M26 6l11 22-6-3-2 3c0-8-1-15-3-22z" fill="#D5DAEA"/><path d="M1 54c10-4 20 2 31-1s20 0 31 0v7H1z" fill="#6FAF4F"/>"##
        }
        "river" => {
            r##"<path d="M4 14c12-10 20-2 28-5 10-4 18-3 28 5v44H4z" fill="#6FAF4F"/><path d="M44 8c6 0 11 2 16 6v44H48z" fill="#4F8A3A"/><path d="M30 9h7c1 7-14 7-10 14 4 6 25 6 24 17-1 9-8 11-8 18H8c0-12 20-13 20-20 0-6-14-7-13-16C16 14 29 15 30 9z" fill="#3FA4E0"/><path d="M27 23c4 6 25 6 24 17-1 9-8 11-8 18H32c0-10 10-12 9-19-1-8-15-8-14-16z" fill="#2B7FBF"/><path d="M33 13c-4 2-8 3-11 6M36 38c0 5-6 7-10 11M17 55c2-3 4-4 7-6" stroke="#BFE6F7" stroke-width="2.500" fill="none" stroke-linecap="round"/><path d="M11 26l5 10H6zM50 14l5 10H45zM55 44l5 11H50z" fill="#2F6B33"/><circle cx="12" cy="46" r="2.500" fill="#C9C3D3"/>"##
        }
        "lake" => {
            r##"<path d="M2 30L16 12l9 12 10-16 27 22z" fill="#8C9CCB"/><path d="M35 8l27 22H40z" fill="#6A7AA8"/><path d="M35 8l6 5-3 3-3-2-4 2zM16 12l5 7-4-1-4 2-2-1z" fill="#FFF"/><path d="M2 28h60v14c0 10-14 18-30 18S2 52 2 42z" fill="#6FAF4F"/><ellipse cx="32" cy="42" rx="26" ry="12" fill="#3FA4E0"/><path d="M50 33c5 2 8 5 8 9 0 7-12 12-26 12 14-3 22-11 18-21z" fill="#2B7FBF"/><path d="M14 40h12M34 48h10M20 46h6" stroke="#BFE6F7" stroke-width="2.500" stroke-linecap="round"/><path d="M34 41h14l-3 4h-8z" fill="#FF6B4A"/><path d="M40 30v11M41 31l6 8h-6z" stroke="#FFF" stroke-width="1.500" fill="#FFF"/><path d="M8 16l6 16H2zM55 17l7 16H48z" fill="#2F6B33"/>"##
        }
        "island" => {
            r##"<path d="M2 46c8-4 14 2 22-1s14 2 20 0 12-2 18 0v7c0 6-6 9-14 9H16C8 61 2 58 2 52z" fill="#1FA6A0"/><path d="M10 47c4-10 12-14 22-14s18 5 22 14c-8 5-36 5-44 0z" fill="#FFD983"/><path d="M39 34c8 2 12 6 15 13-6 4-18 5-28 4 10-3 14-9 13-17z" fill="#E8B75A"/><path d="M31 40c1-10 1-17 5-25" stroke="#8A5A3B" stroke-width="5" fill="none" stroke-linecap="round"/><path d="M36 15C30 5 18 5 13 15c8-3 15-3 23 0zM36 15C40 3 53 2 59 11c-8 0-15 1-23 4zM36 15c-10 0-17 5-18 16 6-7 12-11 18-16zM36 15c10-1 18 4 19 14-6-6-12-10-19-14z" fill="#4F8A3A"/><path d="M36 15c0-8 5-12 13-13-2 6-7 10-13 13z" fill="#6FAF4F"/><circle cx="34" cy="18" r="2.500" fill="#6B4229"/><circle cx="39" cy="19" r="2.500" fill="#6B4229"/><path d="M8 53h10M26 56h12M46 53h9" stroke="#7FD1CB" stroke-width="2.500" stroke-linecap="round"/>"##
        }
        "forest" => {
            r##"<path d="M4 52h56v8H4z" fill="#8FC46B"/><path d="M13 40h4v14h-4zM47 40h4v14h-4zM30 46h5v12h-5z" fill="#6B4229"/><path d="M15 8l8 13h-4l7 12h-4l6 13H2l6-13H4l7-12H7zM49 8l8 13h-4l7 12h-4l6 13H36l6-13h-4l7-12h-4z" fill="#3E7A3A"/><path d="M49 8l8 13h-4l7 12h-4l6 13H49z" fill="#2C5F33"/><path d="M32 3l10 16h-5l9 14h-5l8 17H16l8-17h-5l9-14h-5z" fill="#5FA04A"/><path d="M32 3l10 16h-5l9 14h-5l8 17H33c3-16 2-32-1-47z" fill="#4A8A3E"/>"##
        }
        "tree" => {
            r##"<path d="M27 61c2-8 2-16 1-24h8c-1 8-1 16 2 24z" fill="#8A5A3B"/><path d="M31 46l-9-9M33 42l9-7" stroke="#8A5A3B" stroke-width="4" stroke-linecap="round"/><path d="M13 42C3 41 1 28 9 23 7 13 17 6 25 8c5-8 20-6 22 4 9 0 14 10 9 17 5 8-2 15-10 13-5 5-12 4-15 0-4 5-13 5-18 0z" fill="#6FAF4F"/><path d="M47 12c9 0 14 10 9 17 5 8-2 15-10 13-5 5-12 4-15 0 16-1 22-16 16-30z" fill="#4F8A3A"/><path d="M15 25c1-3 3-5 6-6M29 15c2-1 4-1 6 0" stroke="#A9D67E" stroke-width="3.500" fill="none" stroke-linecap="round"/><path d="M21 33c2-2 4-2 6-1M42 24c2-2 4-1 5 1" stroke="#4F8A3A" stroke-width="3" fill="none" stroke-linecap="round"/>"##
        }
        "sand" => {
            r##"<path d="M43 4h14M50 5v21" stroke="#8A5A3B" stroke-width="5" stroke-linecap="round"/><path d="M43 24h14v14c-3 6-11 6-14 0z" fill="#FF6B4A"/><path d="M51 24h6v14c-1 3-4 4-6 4z" fill="#E2553A"/><path d="M1 56c7-3 11-12 16-22 4-7 10-7 14 0 3 5 7 4 12 3 8-1 12 14 20 19-6 6-56 6-62 0z" fill="#F5CF7D"/><path d="M27 30c2 1 3 2 4 4 3 5 7 4 12 3 8-1 12 14 20 19-4 4-24 5-40 4 12-5 12-18 4-30z" fill="#DDAE55"/><path d="M15 48h.1M22 40h.1M24 52h.1M33 46h.1M41 53h.1M45 45h.1M9 55h.1M52 53h.1M34 55h.1M18 55h.1" stroke="#B5832F" stroke-width="3" stroke-linecap="round"/>"##
        }
        "star" => {
            r##"<path d="M32 3l9 19 21 3-15 14 4 21-19-10-19 10 4-21L2 25l21-3z" fill="#FFC247"/><path d="M32 3l9 19 21 3-15 14 4 21-19-10z" fill="#E8A41F"/><path d="M15 29l9-1.500 3-6" stroke="#FFF1C2" stroke-width="3.500" fill="none" stroke-linecap="round" stroke-linejoin="round"/>"##
        }
        "moon" => {
            r##"<path d="M40 4C22 4 9 16 9 32s13 28 30 28c7 0 13-2 18-6-16 1-27-9-27-23C30 19 36 10 46 5c-2-1-4-1-6-1z" fill="#FFD45E"/><path d="M40 60c7 0 12-2 17-6-16 1-27-9-27-23C30 19 36 10 46 5c-14 2-23 13-23 27 0 15 7 25 17 28z" fill="#E8A41F"/><circle cx="17" cy="28" r="3" fill="#E8A41F"/><circle cx="19" cy="41" r="2" fill="#E8A41F"/><path d="M49 19l2 5 5 1-4 3 1 6-4-3-5 3 1-6-4-3 5-1z" fill="#FFC247"/>"##
        }
        "path" => {
            r##"<path d="M2 24c14-14 24-6 32-10s18-4 28 6v38H2z" fill="#8FC46B"/><path d="M46 12c6 0 11 3 16 8v38H50z" fill="#6FAF4F"/><path d="M27 14h5c4 8-12 8-8 15 5 7 24 6 27 16 2 5 1 9-1 13H14c2-8 14-9 13-16-1-6-15-7-14-15 1-7 14-6 14-13z" fill="#E8C48E"/><path d="M24 29c5 7 24 6 27 16 2 5 1 9-1 13h-9c2-14-19-16-17-29z" fill="#CFA262"/><path d="M36 47h.1M29 55h.1M42 53h.1M20 33h.1M28 37h.1M23 21h.1" stroke="#A87A3E" stroke-width="4" stroke-linecap="round"/><path d="M49 11v24" stroke="#8A5A3B" stroke-width="4" stroke-linecap="round"/><path d="M41 6h15l5 5-5 5H41z" fill="#FF6B4A"/><circle cx="8" cy="33" r="4" fill="#4F8A3A"/>"##
        }
        "stone" => {
            r##"<path d="M3 50c-1-10 6-14 10-22S24 10 34 11s16 7 20 16 8 14 6 23c-1 5-6 7-12 7H13c-6 0-10-2-10-7z" fill="#B4AFC4"/><path d="M42 14c6 3 9 8 12 13 4 9 8 14 6 23-1 5-6 7-12 7H24c14-4 24-22 18-43z" fill="#8B859E"/><path d="M13 28c4-8 11-18 21-17l8 3-8 13-12 5z" fill="#D3CFDE"/><path d="M34 27l5 10-4 7M22 32l-5 10" stroke="#6E6880" stroke-width="2.500" fill="none" stroke-linecap="round"/><path d="M4 58c1-6 9-7 12-1 1 4-12 4-12 1z" fill="#8B859E"/>"##
        }
        "village" => {
            r##"<path d="M2 48C12 36 24 40 34 38s20-4 28 8v14H2z" fill="#6FAF4F"/><path d="M27 19h11v27H27z" fill="#FBE3B0"/><path d="M33 19h5v27h-5z" fill="#DDBB7C"/><path d="M25 20l7.500-10L40 20z" fill="#4C6BC8"/><circle cx="32.500" cy="26" r="2.500" fill="#4C6BC8"/><path d="M7 35h16v16H7zM42 33h15v17H42zM22 41h17v16H22z" fill="#FBF4E6"/><path d="M17 35h6v16h-6zM51 33h6v17h-6zM32 41h7v16h-7z" fill="#E6DAC0"/><path d="M4 37l11-12 11 12zM39 35l10.500-12L61 35zM19 43l11.500-11L42 43z" fill="#FF6B4A"/><path d="M15 25l11 12h-9zM49.500 23L61 35h-9zM30.500 32L42 43h-9z" fill="#E2553A"/><path d="M11 41h5v10h-5zM46 40h5v10h-5zM27 47h6v10h-6z" fill="#1FA6A0"/><circle cx="56" cy="54" r="4" fill="#4F8A3A"/><circle cx="9" cy="55" r="4" fill="#4F8A3A"/>"##
        }
        _ => return None,
    })
}
