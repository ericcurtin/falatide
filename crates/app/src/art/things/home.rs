// SPDX-License-Identifier: Apache-2.0
//! The house, what stands in it, and lights of all kinds.

pub fn art(id: &str) -> Option<&'static str> {
    Some(match id {
        "table" => {
            r##"<path d="M9 26h6v34H9zM49 26h6v34h-6z" fill="#8A5A3B"/><path d="M17 26h5v25h-5zM42 26h5v25h-5z" fill="#6B4229"/><path d="M12 14h40l10 10H2z" fill="#D9A262"/><path d="M2 24h60v7H2z" fill="#B9814F"/><path d="M48 24h14v7H48z" fill="#9A6538"/><path d="M14 18h26M10 21h16" stroke="#C48C4E" stroke-width="2" stroke-linecap="round"/>"##
        }
        "chair" => {
            r##"<path d="M15 4h6v34h-6zM39 4h6v34h-6z" fill="#B9814F"/><path d="M18 8h24v6H18zM18 18h24v6H18z" fill="#D9A262"/><path d="M15 40h5v20h-5zM47 42h6v18h-6z" fill="#8A5A3B"/><path d="M9 44h6v17H9zM40 44h6v17h-6z" fill="#B9814F"/><path d="M16 32h31l7 10H8z" fill="#FF6B4A"/><path d="M8 42h46v5H8z" fill="#E2553A"/>"##
        }
        "sofa" => {
            r##"<path d="M8 32V21c0-5 3-7 7-7h34c4 0 7 2 7 7v11z" fill="#1FA6A0"/><path d="M34 14h15c4 0 7 2 7 7v13H34z" fill="#178580"/><path d="M31 14h3v20h-3z" fill="#126A66"/><path d="M9 30h46v16H9z" fill="#126A66"/><path d="M9 34h22v11H9z" fill="#7FD1CB"/><path d="M33 34h22v11H33z" fill="#5CC0B9"/><path d="M6 26c4 0 6 3 6 6v12h40V32c0-3 2-6 6-6s5 3 5 6v17c0 3-1 4-3 4H4c-2 0-3-1-3-4V32c0-3 1-6 5-6z" fill="#1FA6A0"/><path d="M52 32c0-3 2-6 6-6s5 3 5 6v17c0 3-1 4-3 4h-8z" fill="#178580"/><path d="M12 44h40v3H12z" fill="#178580"/><path d="M6 53h6v6H6zM52 53h6v6h-6z" fill="#8A5A3B"/><path d="M14 23l10-3 4 10-10 4z" fill="#FFC247"/><path d="M39 21h10v11H39z" fill="#FF6B4A"/>"##
        }
        "bed" => {
            r##"<path d="M3 10h6v48H3z" fill="#8A5A3B"/><path d="M9 20h5v24H9z" fill="#B9814F"/><path d="M55 30h6v28h-6z" fill="#8A5A3B"/><path d="M9 40h46v12H9z" fill="#B9814F"/><path d="M9 32h46v10H9z" fill="#E3E8F7"/><path d="M11 32c-1-7 2-9 8-9s11 2 10 9z" fill="#FFC247"/><path d="M26 32c0-4 2-6 6-6h18c4 0 6 3 6 7v12H26z" fill="#4C6BC8"/><path d="M46 26h4c4 0 6 3 6 7v12H46z" fill="#2F4A9E"/><path d="M26 32c0-4 2-6 6-6h3v19h-9z" fill="#8FAAEE"/>"##
        }
        "lamp" => {
            r##"<path d="M20 5h24l12 27H8z" fill="#FFC247"/><path d="M38 5h6l12 27H42z" fill="#E8A41F"/><path d="M24 9l-8 19" stroke="#FFF1C2" stroke-width="4" stroke-linecap="round"/><path d="M8 32h48l3 6H5z" fill="#FFE9A8"/><path d="M29 38h6v6h-6z" fill="#B9814F"/><path d="M32 42c8 0 11 5 8 9l-3 5H27l-3-5c-3-4 0-9 8-9z" fill="#FF6B4A"/><path d="M34 42c7 1 9 5 6 9l-3 5h-5c3-5 4-9 2-14z" fill="#E2553A"/><path d="M20 56h24v4H20z" fill="#8A5A3B"/>"##
        }
        "light" => {
            r##"<path d="M32 3v5M9 13l4 4M55 13l-4 4M3 34h6M61 34h-6" stroke="#E8A41F" stroke-width="4" stroke-linecap="round"/><path d="M32 12c10 0 17 7 17 17 0 8-6 11-7 18H22c-1-7-7-10-7-18 0-10 7-17 17-17z" fill="#FFD95C"/><path d="M36 12c8 2 13 8 13 17 0 8-6 11-7 18h-8c8-10 9-24 2-35z" fill="#F2B22C"/><path d="M22 27c0-4 2-7 6-8" stroke="#FFF" stroke-width="4" fill="none" stroke-linecap="round"/><path d="M28 46v-9l-4-6h16l-4 6v9" stroke="#C9780B" stroke-width="2.500" fill="none" stroke-linejoin="round"/><path d="M22 47h20v9c0 2-3 5-6 5h-8c-3 0-6-3-6-5z" fill="#9C96AC"/><path d="M22 51h20" stroke="#6E6880" stroke-width="2.500"/>"##
        }
        "candle" => {
            r##"<path d="M32 3c5 6 7 9 7 13a7 7 0 0 1-14 0c0-4 2-7 7-13z" fill="#FF8A2B"/><path d="M32 11c2 3 3 4 3 7a3 3 0 0 1-6 0c0-3 1-4 3-7z" fill="#FFE08A"/><path d="M32 21v7" stroke="#6B4229" stroke-width="2.500"/><path d="M24 27h16v23H24z" fill="#FF6B4A"/><path d="M35 27h5v23h-5z" fill="#E2553A"/><path d="M24 27h16v8c0 4-4 4-4 0 0-3-4-3-4 1 0 5-4 5-4 0-1-3-4-1-4 2z" fill="#FFD9C7"/><path d="M50 46a6 6 0 1 1 1 10" stroke="#E8A41F" stroke-width="4" fill="none"/><path d="M8 48h44c0 8-6 12-12 12H20c-6 0-12-4-12-12z" fill="#FFC247"/><path d="M41 48h11c0 8-6 12-12 12h-7c5-3 8-7 8-12z" fill="#E8A41F"/>"##
        }
        "lantern" => {
            r##"<path d="M20 17C20 2 44 2 44 17" stroke="#9C96AC" stroke-width="4" fill="none"/><path d="M22 15l3-6h14l3 6z" fill="#178580"/><path d="M12 22l8-8h24l8 8z" fill="#1FA6A0"/><path d="M15 22h34v29H15z" fill="#FFF1B0"/><path d="M32 25c5 7 8 11 8 16a8 8 0 0 1-16 0c0-5 3-9 8-16z" fill="#FF8A2B"/><path d="M32 34c2 3 4 5 4 8a4 4 0 0 1-8 0c0-3 2-5 4-8z" fill="#FFD95C"/><path d="M14 22h5v29h-5zM45 22h5v29h-5z" fill="#178580"/><path d="M11 50h42v6H11z" fill="#1FA6A0"/><path d="M42 50h11v6H42z" fill="#178580"/><path d="M15 56h7v4h-7zM42 56h7v4h-7z" fill="#178580"/>"##
        }
        "matches" => {
            r##"<g transform="rotate(-8 32 32)"><path d="M13 26V13M21 26V9M29 26V13M37 26V8M45 26V12" stroke="#E8C48E" stroke-width="4.500"/><path d="M13 13V9M21 9V5M29 13V9M37 8V4M45 12V8" stroke="#E4433B" stroke-width="6.500" stroke-linecap="round"/><path d="M7 21h45v11H7z" fill="#B9814F"/><path d="M4 26h51v32H4z" fill="#FFC247"/><path d="M44 26h11v32H44z" fill="#E8A41F"/><path d="M4 51h51v7H4z" fill="#8A5A3B"/><circle cx="26" cy="38" r="10" fill="#2F4A9E"/><path d="M26 30c4 5 5 7 5 9a5 5 0 0 1-10 0c0-2 1-4 5-9z" fill="#FF8A4A"/></g>"##
        }
        "house" => {
            r##"<path d="M42 9h8v16h-8z" fill="#8A5A3B"/><path d="M11 28l21-19 21 19v31H11z" fill="#FFE3A6"/><path d="M42 18l11 10v31H42z" fill="#E8C077"/><path d="M2 33L32 5l30 28-5 5-25-23L7 38z" fill="#E2553A"/><path d="M26 40h12v19H26z" fill="#1FA6A0"/><circle cx="35" cy="50" r="1.500" fill="#FFC247"/><path d="M15 38h8v9h-8zM42 38h8v9h-8z" fill="#4C6BC8"/><circle cx="32" cy="27" r="4.500" fill="#4C6BC8"/><path d="M5 58h54v3H5z" fill="#6FAF4F"/>"##
        }
        "door" => {
            r##"<path d="M10 3h44v55H10z" fill="#B9814F"/><path d="M15 8h34v50H15z" fill="#FF6B4A"/><path d="M41 8h8v50h-8z" fill="#E2553A"/><path d="M20 28h10v24H20zM34 28h10v24H34z" fill="#C8432B"/><path d="M20 23c0-12 24-12 24 0z" fill="#FFE08A"/><path d="M32 13v10" stroke="#C8432B" stroke-width="2.500"/><circle cx="44" cy="40" r="3.500" fill="#FFC247"/><path d="M6 57h52v4H6z" fill="#9C96AC"/>"##
        }
        "window" => {
            r##"<path d="M8 6h48v46H8z" fill="#B9814F"/><path d="M12 10h40v38H12z" fill="#8FD3F5"/><circle cx="42" cy="19" r="5" fill="#FFC247"/><path d="M12 38c8-8 14-4 20-2s12-2 20-6v18H12z" fill="#6FAF4F"/><path d="M30 10h4v38h-4zM12 27h40v4H12z" fill="#FFF4DF"/><path d="M9 7h15c1 15-4 24-13 30L9 45zM55 7H40c1 15 4 24 13 30l2 8z" fill="#FF6B4A"/><path d="M15 7c1 12-1 20-5 28M49 7c-1 12 1 20 5 28" stroke="#E2553A" stroke-width="3" fill="none"/><path d="M4 3h56v6H4z" fill="#8A5A3B"/><path d="M4 51h56v7H4z" fill="#8A5A3B"/>"##
        }
        "stairs" => {
            r##"<path d="M4 48h14V37h13V26h13V15h16v45H4z" fill="#B9814F"/><path d="M4 48h14v5H4zM18 37h13v5H18zM31 26h13v5H31zM44 15h16v5H44z" fill="#F0C68C"/><path d="M18 42v11H4M31 31v11M44 20v11" stroke="#8A5A3B" stroke-width="2" fill="none"/><path d="M9 48V29M24 37V18M37 26V8" stroke="#2F9B95" stroke-width="3.500"/><path d="M6 31L44 3" stroke="#1FA6A0" stroke-width="5" stroke-linecap="round"/>"##
        }
        "fridge" => {
            r##"<rect x="12" y="3" width="40" height="55" rx="5" fill="#A8DDE8"/><path d="M43 3h4c3 0 5 2 5 5v45c0 3-2 5-5 5h-4z" fill="#74B8C9"/><path d="M12 23h40v3H12z" fill="#4E93A6"/><path d="M18 10v8M18 31v14" stroke="#4A5578" stroke-width="4" stroke-linecap="round"/><path d="M28 31h11v10H28z" fill="#FFF"/><path d="M30 39l4-6 4 6z" fill="#6FAF4F"/><circle cx="33" cy="30" r="2.500" fill="#E4433B"/><circle cx="33" cy="13" r="3" fill="#FFC247"/><path d="M16 58h7v3h-7zM41 58h7v3h-7z" fill="#4A5578"/>"##
        }
        "shelf" => {
            r##"<path d="M4 3h56v58H4z" fill="#B9814F"/><path d="M9 8h46v12H9zM9 25h46v13H9zM9 43h46v13H9z" fill="#6B4229"/><path d="M12 10h5v10h-5zM24 9h4v11h-4zM12 28h5v10h-5zM44 27h5v11h-5z" fill="#FF6B4A"/><path d="M18 9h5v11h-5zM18 27h4v11h-4zM36 46h5v10h-5z" fill="#FFC247"/><path d="M29 11h5v9h-5zM39 28h4v10h-4zM42 45h5v11h-5z" fill="#4DB8B2"/><path d="M36 20l3-11 4 1-3 10zM50 29h4v9h-4z" fill="#8FAAEE"/><path d="M12 48h16v8H12z" fill="#E8C48E"/><circle cx="29" cy="33" r="5" fill="#6FAF4F"/><path d="M46 14h6v6h-6zM26 34h6v4h-6z" fill="#FFD9C7"/>"##
        }
        "mirror" => {
            r##"<path d="M32 2c4 0 5 3 5 5H27c0-2 1-5 5-5z" fill="#E8A41F"/><ellipse cx="32" cy="31" rx="22" ry="27" fill="#FFC247"/><path d="M32 4c12 0 22 12 22 27S44 58 32 58c12-6 17-16 17-27S44 9 32 4z" fill="#E8A41F"/><ellipse cx="32" cy="31" rx="17" ry="22" fill="#A8DDEB"/><path d="M41 12c5 4 8 11 8 19 0 12-8 22-17 22-3 0-6-1-8-3z" fill="#7FC2D6"/><path d="M21 34l15-19M25 41l17-21" stroke="#FFF" stroke-width="4" stroke-linecap="round"/><path d="M26 57h12l3 4H23z" fill="#E8A41F"/>"##
        }
        "picture" => {
            r##"<path d="M22 14L32 3l10 11" stroke="#9C96AC" stroke-width="2.500" fill="none"/><circle cx="32" cy="4" r="2.500" fill="#9C96AC"/><path d="M3 12h58v46H3z" fill="#E8A41F"/><path d="M3 12h58l-5 5H8v36l-5 5z" fill="#FFC247"/><path d="M9 18h46v34H9z" fill="#FFB38A"/><circle cx="24" cy="31" r="6" fill="#FFF1B0"/><path d="M27 40l12-17 16 20v3H22z" fill="#7A3E8E"/><path d="M39 23l16 20v3H42c2-8 1-16-3-23z" fill="#5E2C70"/><path d="M9 40h46v12H9z" fill="#1FA6A0"/><path d="M17 45h14M34 48h13M14 49h8" stroke="#7FD1CB" stroke-width="2.500" stroke-linecap="round"/>"##
        }
        "towel" => {
            r##"<path d="M4 9h56" stroke="#9C96AC" stroke-width="5" stroke-linecap="round"/><path d="M30 6h20c2 0 3 1 3 3v36H30z" fill="#178580"/><path d="M12 9c0-2 1-3 3-3h27c-2 0-3 1-3 3v46H12z" fill="#1FA6A0"/><path d="M33 9h6v46h-6z" fill="#17938D"/><path d="M12 38h27v4H12zM12 45h27v3H12zM39 33h14v4H39z" fill="#FFC247"/><path d="M14 55v5M19 55v5M24 55v5M29 55v5M34 55v5M38 55v5M43 45v4M48 45v4M52 45v4" stroke="#7FD1CB" stroke-width="2.500"/>"##
        }
        "key" => {
            r##"<g transform="rotate(-40 32 32)"><path d="M26 28h36v9h-5v7h-6v-7h-4v5h-6v-5H26z" fill="#FFC247"/><path d="M26 33h36v4h-5v7h-6v-7h-4v5h-6v-5H26z" fill="#E8A41F"/><circle cx="15" cy="32" r="15" fill="#FFC247"/><path d="M27 23a15 15 0 0 1-22 20c10 2 21-6 22-20z" fill="#E8A41F"/></g><circle cx="16.500" cy="44" r="6" fill="#8A5A1B"/>"##
        }
        "soap" => {
            r##"<circle cx="16" cy="15" r="8" fill="#A8DDEB"/><circle cx="33" cy="9" r="6" fill="#A8DDEB"/><circle cx="46" cy="17" r="7" fill="#A8DDEB"/><path d="M13 14c0-2 1-3 3-3M31 8l1-1M43 16c0-2 1-3 3-3" stroke="#FFF" stroke-width="3" fill="none" stroke-linecap="round"/><rect x="6" y="26" width="52" height="26" rx="12" fill="#E86C89"/><rect x="6" y="23" width="52" height="24" rx="12" fill="#FF9DB4"/><rect x="14" y="28" width="36" height="13" rx="6.500" fill="#F07F9B"/><path d="M20 35c4-5 8 4 12 0s8 4 12 0" stroke="#FFD3DD" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M2 48h60c-2 8-8 11-14 11H16C10 59 4 56 2 48z" fill="#1FA6A0"/><circle cx="50" cy="45" r="5" fill="#D6EFF8"/><circle cx="42" cy="48" r="4" fill="#D6EFF8"/><circle cx="57" cy="47" r="3" fill="#D6EFF8"/>"##
        }
        "clock" => {
            r##"<circle cx="32" cy="32" r="29" fill="#2F9B95"/><path d="M32 3a29 29 0 0 1 0 58c14-6 22-16 22-29S46 9 32 3z" fill="#178580"/><circle cx="32" cy="32" r="23" fill="#FFF"/><path d="M45 13a23 23 0 0 1-27 37c18 2 32-16 27-37z" fill="#DDE1EE"/><path d="M32 13v4M32 47v4M13 32h4M47 32h4" stroke="#1B2350" stroke-width="4" stroke-linecap="round"/><path d="M45.500 18.500h.1M45.500 45.500h.1M18.500 18.500h.1M18.500 45.500h.1" stroke="#9C96AC" stroke-width="4" stroke-linecap="round"/><path d="M32 32V19" stroke="#1B2350" stroke-width="4" stroke-linecap="round"/><path d="M32 32l9 6" stroke="#FF6B4A" stroke-width="5" stroke-linecap="round"/><circle cx="32" cy="32" r="3.500" fill="#1B2350"/>"##
        }
        "alarm-clock" => {
            r##"<path d="M15 50l-6 9M49 50l6 9" stroke="#9C96AC" stroke-width="5" stroke-linecap="round"/><path d="M28 10h8v7h-8z" fill="#9C96AC"/><path d="M26 9h12" stroke="#9C96AC" stroke-width="5" stroke-linecap="round"/><path d="M7 24C1 14 10 4 22 8zM57 24c6-10-3-20-15-16z" fill="#FFC247"/><path d="M57 24c6-10-3-20-15-16l7 5c5 3 7 6 8 11z" fill="#E8A41F"/><circle cx="32" cy="36" r="23" fill="#FF6B4A"/><path d="M42 15a23 23 0 0 1-14 44c18-6 24-26 14-44z" fill="#E2553A"/><circle cx="32" cy="36" r="17" fill="#FFF"/><path d="M32 36V25" stroke="#1B2350" stroke-width="4" stroke-linecap="round"/><path d="M32 36l-7 5" stroke="#1B2350" stroke-width="4" stroke-linecap="round"/><path d="M32 22v1M32 49v1M18 36h1M45 36h1" stroke="#9C96AC" stroke-width="3" stroke-linecap="round"/><circle cx="32" cy="36" r="3" fill="#FF6B4A"/>"##
        }
        "radio" => {
            r##"<path d="M44 20L58 3" stroke="#9C96AC" stroke-width="3.500" stroke-linecap="round"/><path d="M12 22v-5c0-3 2-5 5-5h20c3 0 5 2 5 5v5" stroke="#8A5A3B" stroke-width="4" fill="none"/><rect x="3" y="20" width="58" height="37" rx="6" fill="#FF6B4A"/><path d="M50 20h5c3 0 6 3 6 6v25c0 3-3 6-6 6h-5z" fill="#E2553A"/><circle cx="19" cy="39" r="12" fill="#A8371F"/><circle cx="19" cy="39" r="9" fill="#FFD9C7"/><path d="M13 36h12M12 40h14M14 44h10" stroke="#A8371F" stroke-width="2"/><path d="M35 26h22v11H35z" fill="#FFF1B0"/><path d="M39 32v3M43 30v5M47 32v3M51 32v3" stroke="#8A5A3B" stroke-width="2"/><path d="M45 27v9" stroke="#E4433B" stroke-width="2"/><circle cx="40" cy="47" r="4.500" fill="#FFC247"/><circle cx="53" cy="47" r="4.500" fill="#FFC247"/>"##
        }
        "television" => {
            r##"<path d="M22 15L13 3M36 15L47 3" stroke="#9C96AC" stroke-width="3.500" stroke-linecap="round"/><path d="M13 54l-3 7M51 54l3 7" stroke="#8A5A3B" stroke-width="5" stroke-linecap="round"/><rect x="3" y="14" width="58" height="42" rx="7" fill="#B9814F"/><path d="M50 14h4c4 0 7 3 7 7v28c0 4-3 7-7 7h-4z" fill="#8A5A3B"/><rect x="8" y="19" width="38" height="32" rx="7" fill="#1B2350"/><rect x="11" y="22" width="32" height="26" rx="5" fill="#8FD3F5"/><circle cx="35" cy="29" r="4" fill="#FFC247"/><path d="M11 42l8-9 7 7 5-4 12 9c0 2-2 3-4 3H16c-3 0-5-2-5-5z" fill="#6FAF4F"/><circle cx="54" cy="27" r="3.500" fill="#FFC247"/><circle cx="54" cy="37" r="3.500" fill="#FFC247"/><path d="M51 45h6M51 49h6" stroke="#E8C48E" stroke-width="2"/>"##
        }
        "telephone" => {
            r##"<path d="M14 24h36l9 28c1 4-1 7-5 7H10c-4 0-6-3-5-7z" fill="#E4433B"/><path d="M42 24h8l9 28c1 4-1 7-5 7H44c4-12 3-24-2-35z" fill="#B82A26"/><path d="M4 24C2 10 18 5 32 5s30 5 28 19c0 2-2 3-4 3h-9c-2 0-3-1-3-3v-4c-6-2-18-2-24 0v4c0 2-1 3-3 3H8c-2 0-4-1-4-3z" fill="#FF6B55"/><path d="M44 7c10 2 17 7 16 17 0 2-2 3-4 3h-9c-2 0-3-1-3-3v-4c3-3 3-8 0-13z" fill="#D9382F"/><circle cx="32" cy="41" r="13" fill="#FBF4E6"/><path d="M32 32h.1M39 35h.1M41 42h.1M37 48h.1M25 35h.1M23 42h.1M27 48h.1" stroke="#8E1F1C" stroke-width="5" stroke-linecap="round"/><circle cx="32" cy="41" r="4" fill="#FFC247"/>"##
        }
        "mobile" => {
            r##"<g transform="rotate(12 32 32)"><rect x="15" y="2" width="34" height="60" rx="7" fill="#5B5F86"/><path d="M42 2c4 0 7 3 7 7v46c0 4-3 7-7 7z" fill="#3B3F66"/><rect x="18" y="7" width="28" height="48" rx="3" fill="#CDEBF5"/><rect x="21" y="11" width="22" height="14" rx="3" fill="#1FA6A0"/><path d="M25 15h14M25 20h8" stroke="#FFF" stroke-width="2.500" stroke-linecap="round"/><rect x="21" y="29" width="9" height="9" rx="2.500" fill="#FF6B4A"/><rect x="34" y="29" width="9" height="9" rx="2.500" fill="#FFC247"/><rect x="21" y="42" width="9" height="9" rx="2.500" fill="#6FAF4F"/><rect x="34" y="42" width="9" height="9" rx="2.500" fill="#4C6BC8"/><circle cx="32" cy="58.500" r="2" fill="#CDEBF5"/></g>"##
        }
        "toilet" => {
            r##"<path d="M14 5h28v20H14z" fill="#DCE6F2"/><path d="M33 5h9v20h-9z" fill="#B4C4DA"/><path d="M12 3h32v6H12z" fill="#9DB2CE"/><path d="M37 13h7" stroke="#E8A41F" stroke-width="4" stroke-linecap="round"/><path d="M12 25h38c6 0 8 3 8 6 0 9-8 15-17 17l1 12H18l1-12c-5-4-8-12-7-23z" fill="#DCE6F2"/><path d="M50 25c6 0 8 3 8 6 0 9-8 15-17 17l1 12h-9c0-10 1-14 5-18 6-4 9-9 9-17z" fill="#B4C4DA"/><path d="M11 24h40c5 0 8 2 8 5s-2 4-5 4H15c-3 0-5-3-4-9z" fill="#1FA6A0"/><path d="M46 24h5c5 0 8 2 8 5s-2 4-5 4h-8z" fill="#178580"/><path d="M14 57h32v4H14z" fill="#9DB2CE"/>"##
        }
        "rope" => {
            r##"<path d="M45 50c5 5 13 1 15 10" stroke="#7A4F2E" stroke-width="9" fill="none" stroke-linecap="round"/><path d="M45 50c5 5 13 1 15 10" stroke="#E0AC68" stroke-width="6" fill="none" stroke-linecap="round"/><g fill="none" stroke="#7A4F2E" stroke-width="10.500"><ellipse cx="29" cy="34" rx="22" ry="23"/><ellipse cx="29" cy="34" rx="12" ry="14"/></g><g fill="none" stroke="#E0AC68" stroke-width="7.500"><ellipse cx="29" cy="34" rx="22" ry="23"/><ellipse cx="29" cy="34" rx="12" ry="14"/></g><path d="M48 32l6 5M47 39l4 7M45 45l1 8M40 50l-1 8M34 53l-3 7M28 54l-6 5M21 52l-7 3M16 48l-8 0M12 43l-7 -3M10 36l-6 -5M11 29l-4 -7M13 23l-1 -8M18 18l1 -8M42 20l8 0M46 25l7 3M38 35l4 7M36 41l0 8M32 44l-4 7M27 45l-7 3M23 42l-8 -2M20 36l-6 -5M21 30l-3 -8M24 25l2 -8M28 23l6 -5M33 24l8 0M37 29l7 4" stroke="#9A6538" stroke-width="2" stroke-linecap="round"/><path d="M20 4h18v22H20z" fill="#7A4F2E"/><path d="M19 7h20M19 13h20M19 19h20M19 25h20" stroke="#F3CB8E" stroke-width="4.500" stroke-linecap="round"/><path d="M57 58l6-1 .5 5h-6z" fill="#FF6B4A"/>"##
        }
        "ladder" => {
            r##"<path d="M40 7l16 53" stroke="#8A5A3B" stroke-width="5" stroke-linecap="round"/><path d="M33 7l14 53" stroke="#8A5A3B" stroke-width="4" stroke-linecap="round"/><path d="M25 17h16M21 27h22M18 37h27M14 47h34" stroke="#F0C68C" stroke-width="5"/><path d="M27 6L9 60M38 6l12 54" stroke="#D9A262" stroke-width="5.500" stroke-linecap="round"/><path d="M22 3h21v7H22z" fill="#FF6B4A"/>"##
        }
        "gift" => {
            r##"<path d="M32 17C24 2 10 3 12 11c1 5 10 6 20 6zM32 17C40 2 54 3 52 11c-1 5-10 6-20 6z" fill="none" stroke="#FFC247" stroke-width="5"/><path d="M8 28h48v32H8z" fill="#9A55B2"/><path d="M45 28h11v32H45z" fill="#7A3E8E"/><path d="M4 17h56v13H4z" fill="#B673CC"/><path d="M46 17h14v13H46z" fill="#9A55B2"/><path d="M27 17h10v43H27z" fill="#FFC247"/><path d="M33 17h4v43h-4z" fill="#E8A41F"/>"##
        }
        "parcel" => {
            r##"<path d="M3 21l29 10v31L5 52c-1 0-2-1-2-3z" fill="#D9A262"/><path d="M61 21L32 31v31l27-10c1 0 2-1 2-3z" fill="#A87238"/><path d="M3 21l29-11 29 11-29 10z" fill="#EDC189"/><path d="M14 17l29 10v8l8-3v-8L22 14z" fill="#FFF1D0"/><path d="M43 27l8-3v8l-8 3z" fill="#E0C690"/><path d="M7 31l17 6v14L7 45z" fill="#FFF"/><path d="M10 36l10 3.500M10 40.500l7 2.500" stroke="#4C6BC8" stroke-width="2.500" stroke-linecap="round"/><path d="M47 43l9-3v9l-9 3z" fill="#FF6B4A"/><path d="M36 53l7-2.500" stroke="#6E4522" stroke-width="3" stroke-linecap="round"/><path d="M37 49v-5M34.500 46.500L37 43l2.500 1.500" stroke="#6E4522" stroke-width="2" fill="none"/>"##
        }
        _ => return None,
    })
}
