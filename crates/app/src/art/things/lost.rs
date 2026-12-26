// SPDX-License-Identifier: Apache-2.0
//! What Nipper the crab took, one thing for each unit. The names are in the interface texts.

pub fn art(id: &str) -> Option<&'static str> {
    Some(match id {
        // One flip-flop.
        "lost-u01" => {
            r##"<g transform="rotate(24 32 32)"><path d="M20 22C18 8 24 2 33 2s14 8 12 20c-1 8-3 12-2 20 1 12-3 20-11 20s-12-7-11-19c1-8 0-13-1-21z" fill="#178580"/><path d="M18 20C16 7 22 1 31 1s14 7 12 19c-1 8-3 12-2 20 1 12-3 19-11 19s-12-6-11-18c1-8 0-13-1-21z" fill="#1FA6A0"/><path d="M24 48c0-3 12-3 12 0 0 7-12 7-12 0zM23 17c0-10 15-10 15 0 0 6-15 6-15 0z" fill="#7FD1CB"/><path d="M31 13C21 20 17 28 18 36M31 13c9 6 13 13 11 22" stroke="#FF6B4A" stroke-width="5.500" fill="none" stroke-linecap="round"/><circle cx="31" cy="13" r="4.500" fill="#FFC247"/></g>"##
        }
        // One oar.
        "lost-u02" => {
            r##"<g transform="rotate(38 32 32)"><path d="M29 0h6v38h-6z" fill="#D9A262"/><path d="M32 0h3v38h-3z" fill="#B9814F"/><path d="M25-5h14v6H25z" fill="#8A5A3B"/><path d="M28 32h8c5 5 6 11 6 17 0 10-3 17-10 17s-10-7-10-17c0-6 1-12 6-17z" fill="#FF6B4A"/><path d="M32 32h4c5 5 6 11 6 17 0 10-3 17-10 17z" fill="#E2553A"/><path d="M22 47h20v7H22z" fill="#FFF4DF"/><path d="M27 12h10v7H27z" fill="#1FA6A0"/></g><path d="M4 12c4-3 6 2 10-1M3 20c4-3 6 2 10-1" stroke="#4DB3E6" stroke-width="3" fill="none" stroke-linecap="round"/>"##
        }
        // The doorknob of the boathouse.
        "lost-u03" => {
            r##"<path d="M10 3h22c3 0 5 2 5 5v48c0 3-2 5-5 5H10c-3 0-5-2-5-5V8c0-3 2-5 5-5z" fill="#E8A41F"/><path d="M10 3h16c3 0 5 2 5 5v48c0 3-2 5-5 5H10c-3 0-5-2-5-5V8c0-3 2-5 5-5z" fill="#FFC247"/><path d="M14 9h.1M24 9h.1M14 55h.1M24 55h.1" stroke="#8A5A1B" stroke-width="4" stroke-linecap="round"/><path d="M19 38a4 4 0 0 1 2 7l2 6h-8l2-6a4 4 0 0 1 2-7z" fill="#5A3A10"/><path d="M20 17h20v13H20z" fill="#B97A0C"/><circle cx="46" cy="24" r="15" fill="#FFC247"/><path d="M52 10a15 15 0 0 1-14 26c12 0 20-14 14-26z" fill="#E8A41F"/><path d="M37 22c1-4 3-6 6-7" stroke="#FFF1C2" stroke-width="4" fill="none" stroke-linecap="round"/>"##
        }
        // The pencil from behind Bruno's ear, chewed.
        "lost-u04" => {
            r##"<g transform="rotate(-48 32 32)"><path d="M21 42h22L32 62z" fill="#F3D2A2"/><path d="M27.500 54h9L32 62z" fill="#3B3F5C"/><path d="M21 11h22v32l-4 2-3.500-2-3.500 2-3.500-2-3.500 2-4-2z" fill="#FFC247"/><path d="M36 11h7v32l-4 2-3-2z" fill="#E8A41F"/><path d="M20 2h24v7H20z" fill="#B4AFC4"/><path d="M20 2c0-8 24-8 24 0z" fill="#FF7F92"/><path d="M21 10h22v3H21z" fill="#8B859E"/><g fill="#F3D2A2"><circle cx="20.500" cy="20" r="4"/><circle cx="21" cy="27" r="3.500"/><circle cx="43.500" cy="23" r="4.500"/><circle cx="43.500" cy="32" r="3.500"/></g><path d="M27 19l4 2M28 27l5-2M29 33l4 2" stroke="#B97A0C" stroke-width="2.500" stroke-linecap="round"/></g><path d="M37 8l3-5M45 14l5-4M11 40l-5 3M20 47l-3 5" stroke="#E2553A" stroke-width="3" stroke-linecap="round"/>"##
        }
        // The paper parasol from an ice cream.
        "lost-u05" => {
            r##"<g transform="rotate(-18 32 30)"><path d="M32 6v54" stroke="#D9A262" stroke-width="3.500" stroke-linecap="round"/><path d="M2 32L30 9h4l28 23-7 3-7-2-8 4-8-3-8 3-8-4-7 2z" fill="#FF8FA8"/><path d="M34 9l28 23-7 3-7-2-8 4L32 9z" fill="#E86C89"/><path d="M32 9L16 33l8 4 8-3zM32 9l8 28-8-3z" fill="#FFE08A"/><path d="M7 28l12-1M45 27l12 1" stroke="#7A3E8E" stroke-width="3" stroke-linecap="round"/><circle cx="28" cy="25" r="2.500" fill="#E4433B"/><circle cx="34" cy="22" r="2.500" fill="#E4433B"/><path d="M29 46h6v4h-6z" fill="#1FA6A0"/></g>"##
        }
        // A coin with a bite in it.
        "lost-u06" => {
            r##"<path d="M32 5a28 28 0 1 0 27 33c-4 2-8 0-8-4-5 0-8-5-5-9-4-3-3-9 1-11-4-6-9-9-15-9z" fill="#B97A0C"/><path d="M30 3a28 28 0 1 0 27 33c-4 2-8 0-8-4-5 0-8-5-5-9-4-3-3-9 1-11-4-6-9-9-15-9z" fill="#FFC247"/><path d="M30 10a21 21 0 1 0 19 30" stroke="#E8A41F" stroke-width="3.500" fill="none" stroke-linecap="round"/><path d="M29 19l4 8 9 1-7 6 2 9-8-5-8 5 2-9-7-6 9-1z" fill="#E8A41F"/><path d="M54 14h.1M59 21h.1M52 23h.1" stroke="#E8A41F" stroke-width="4.500" stroke-linecap="round"/>"##
        }
        // The half-kilo weight.
        "lost-u07" => {
            r##"<path d="M26 14h12v12H26z" fill="#B97A0C"/><ellipse cx="32" cy="10" rx="13" ry="7.500" fill="#FFC247"/><path d="M36 3c5 1 9 4 9 7 0 4-6 7.500-13 7.500 5-3 7-9 4-14.500z" fill="#E8A41F"/><path d="M14 28c0-5 5-6 10-6h16c5 0 10 1 10 6l5 27c0 5-5 6-10 6H19c-5 0-10-1-10-6z" fill="#FFC247"/><path d="M39 22h1c5 0 10 1 10 6l5 27c0 5-5 6-10 6h-8c5-12 5-26 2-39z" fill="#E8A41F"/><path d="M11 47h43l1 5H10z" fill="#B97A0C"/><path d="M20 30l-3 13" stroke="#FFF1C2" stroke-width="4.500" stroke-linecap="round"/>"##
        }
        // The other sock, with a hole.
        "lost-u08" => {
            r##"<path d="M2 8c20 5 40 5 60 0" stroke="#9C96AC" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M20 11h22v22c0 5 2 8 6 11l7 5c5 4 4 13-3 14-5 1-9-1-13-4L26 48c-4-3-6-7-6-12z" fill="#FFC247"/><path d="M20 11h7c-1 20 6 38 25 52-5 1-9-1-13-4L26 48c-4-3-6-7-6-12z" fill="#E8A41F"/><path d="M20 18h22v6H20zM20 30h22v3l1 4H20z" fill="#7A3E8E"/><path d="M48 44l7 5c5 4 4 13-3 14-5 1-9-1-13-4 1-7 4-12 9-15z" fill="#7A3E8E"/><circle cx="50" cy="54" r="5" fill="#FFD9C7"/><circle cx="29" cy="44" r="3" fill="#7A3E8E"/><path d="M27 2h7v17h-7z" fill="#FF6B4A"/><path d="M30.500 8v11" stroke="#A8371F" stroke-width="2"/>"##
        }
        // The weathercock.
        "lost-u09" => {
            r##"<path d="M32 42v20M8 54h44" stroke="#6E6A90" stroke-width="4" stroke-linecap="round"/><path d="M50 47l12 7-12 7zM2 48h8l4 6-4 6H2l4-6z" fill="#FF6B4A"/><path d="M8 34C-1 28 0 12 11 6c-1 5 0 8 3 10 1-6 5-9 10-9-3 6-2 12 3 15 5 2 9-1 10-6 1-7 5-10 10-10s8 4 8 9c0 14-4 29-22 29-12 0-20-4-25-10z" fill="#FFC247"/><path d="M50 7c3 2 5 5 5 8 0 14-4 29-22 29-9 0-16-2-21-6 22 2 36-9 38-31z" fill="#E8A41F"/><path d="M39 8c-1-5 3-6 5-3 1-5 5-5 6-1 4-2 6 1 4 5-4-3-10-4-15-1z" fill="#E4433B"/><path d="M55 14l7 3-7 3zM51 20c4 0 5 7 1 8-3-1-3-6-1-8z" fill="#E4433B"/><circle cx="48" cy="14" r="2.200" fill="#1B1A2E"/><path d="M19 28c5 5 12 5 17 0" stroke="#B97A0C" stroke-width="3" fill="none" stroke-linecap="round"/>"##
        }
        // A photo of Nipper, in a frame.
        "lost-u10" => {
            r##"<path d="M46 50l10 12H40z" fill="#8A5A3B"/><rect x="5" y="3" width="54" height="54" rx="6" fill="#7A3E8E"/><path d="M50 3h3c3 0 6 3 6 6v42c0 3-3 6-6 6h-3z" fill="#5E2C70"/><rect x="11" y="9" width="42" height="42" rx="3" fill="#FFF4DF"/><path d="M15 13h34v34H15z" fill="#8FD3F5"/><path d="M15 39h34v8H15z" fill="#FFD983"/><path d="M23 30c-6 0-7-6-5-10 2 2 3 2 5 0 3 3 3 7 0 10zM41 30c6 0 7-6 5-10-2 2-3 2-5 0-3 3-3 7 0 10z" fill="#FF6B4A"/><path d="M21 40l-4 3M43 40l4 3" stroke="#C7412A" stroke-width="2.500" stroke-linecap="round"/><ellipse cx="32" cy="36" rx="12" ry="8.500" fill="#FF6B4A"/><path d="M28 29v-4M36 29v-4" stroke="#E2553A" stroke-width="2.500"/><circle cx="28" cy="24" r="3.200" fill="#FFF"/><circle cx="36" cy="24" r="3.200" fill="#FFF"/><circle cx="28.500" cy="24.500" r="1.500" fill="#1B1A2E"/><circle cx="35.500" cy="24.500" r="1.500" fill="#1B1A2E"/><path d="M28 37c2 3 6 3 8 0" stroke="#7A1F12" stroke-width="2.500" fill="none" stroke-linecap="round"/>"##
        }
        // The bath plug.
        "lost-u11" => {
            r##"<path d="M32 26C32 8 44 2 50 8s-2 14-8 10S30 4 10 6" stroke="#9C96AC" stroke-width="4" fill="none" stroke-dasharray="1 5.500" stroke-linecap="round"/><circle cx="8" cy="6" r="4" fill="none" stroke="#9C96AC" stroke-width="3"/><circle cx="32" cy="27" r="5" fill="none" stroke="#9C96AC" stroke-width="3.500"/><path d="M10 38h44l-6 17c-4 7-28 7-32 0z" fill="#E4433B"/><path d="M44 38h10l-6 17c-2 3-7 5-12 5 5-6 8-13 8-22z" fill="#B82A26"/><ellipse cx="32" cy="38" rx="26" ry="8" fill="#FF7F6B"/><path d="M58 38c0 5-12 8-26 8S6 43 6 38c8 5 44 5 52 0z" fill="#E4433B"/><ellipse cx="32" cy="35" rx="9" ry="3" fill="#B82A26"/><circle cx="12" cy="57" r="3.500" fill="#A8DDEB"/><circle cx="54" cy="53" r="4.500" fill="#A8DDEB"/><circle cx="58" cy="61" r="2.500" fill="#A8DDEB"/>"##
        }
        // A false moustache.
        "lost-u12" => {
            r##"<g transform="translate(0 -2)"><path d="M32 26c-6-9-17-9-22 1-3 5-6 6-9 4 0 12 8 18 17 17 7-1 12-5 14-11 2 6 7 10 14 11 9 1 17-5 17-17-3 2-6 1-9-4-5-10-16-10-22-1z" fill="#8A4A2B"/><path d="M32 37c2 6 7 10 14 11 9 1 17-5 17-17-6 9-20 11-31-5z" fill="#653219"/><path d="M14 32c3-4 8-4 12-1M10 40c4 1 9 0 13-3" stroke="#C47A4C" stroke-width="3" fill="none" stroke-linecap="round"/></g>"##
        }
        // The minute hand of the station clock.
        "lost-u13" => {
            r##"<g transform="rotate(35 32 32)"><path d="M32-6l7 14-4 6v28h-6V14l-4-6z" fill="#5B6BB0"/><path d="M32-6l7 14-4 6v28h-3z" fill="#3D4C8C"/><circle cx="32" cy="24" r="5.500" fill="none" stroke="#5B6BB0" stroke-width="4"/><circle cx="32" cy="47" r="11" fill="#FFC247"/><path d="M36 37a11 11 0 0 1-8 20c8-2 11-12 8-20z" fill="#E8A41F"/><circle cx="32" cy="47" r="4" fill="#5A3A10"/><path d="M29 57h6v12h-6z" fill="#5B6BB0"/></g><path d="M8 16c1-3 3-5 6-6M5 26c0-2 0-3 1-5M50 57c3-1 5-3 6-6" stroke="#9C96AC" stroke-width="3" fill="none" stroke-linecap="round"/>"##
        }
        // The steering wheel of the bus.
        "lost-u14" => {
            r##"<circle cx="32" cy="32" r="25" fill="none" stroke="#6A5A8C" stroke-width="9"/><path d="M41 8a25 25 0 0 1-18 47" stroke="#4C3E6B" stroke-width="9" fill="none"/><path d="M10 28h44v8c-8 0-12 4-14 19H24c-2-15-6-19-14-19z" fill="#C9C3D3"/><path d="M42 28h12v8c-8 0-12 4-14 19h-6c0-12 2-20 8-27z" fill="#9C96AC"/><circle cx="32" cy="35" r="9" fill="#FF6B4A"/><path d="M29 38v-5c0-5 6-5 6 0v5z" fill="#FFF"/><path d="M27 39h10" stroke="#FFF" stroke-width="2.500" stroke-linecap="round"/>"##
        }
        // The rubber duck from the fountain.
        "lost-u15" => {
            r##"<path d="M4 34c4 3 8 4 13 1 2-4 0-7-1-11C14 12 22 3 32 4c11 0 17 8 15 18-1 5-3 7-1 10 6 1 12 5 12 12 0 9-8 13-24 13C14 57 4 50 4 34z" fill="#FFD43B"/><path d="M41 6c5 3 7 9 6 16-1 5-3 7-1 10 6 1 12 5 12 12 0 9-8 13-24 13-9 0-16-2-21-5 24 2 38-8 31-20-3-5 3-14-3-26z" fill="#E8A41F"/><path d="M42 18c6-3 13-3 18 0-3 7-12 9-18 6z" fill="#FF6B4A"/><path d="M43 23c6 1 12 0 16-3-3 6-11 7-17 4z" fill="#C8432B"/><circle cx="34" cy="16" r="3.500" fill="#1B1A2E"/><circle cx="33" cy="15" r="1.200" fill="#FFF"/><path d="M18 40c5-4 12-4 18-1-2 8-14 10-18 1z" fill="#E8A41F"/><path d="M1 56c6-4 9 2 15 0s9 2 16 0 9 2 15 0 10-2 16 0v6H1z" fill="#4DB3E6"/>"##
        }
        // Somebody's toothbrush.
        "lost-u16" => {
            r##"<g transform="rotate(-38 32 32) translate(2 5) scale(.92)"><path d="M-4 30h44c4 0 4-2 8-2h18c5 0 5 11 0 11H48c-4 0-4-1-8-1H-4c-5 0-5-8 0-8z" fill="#1FA6A0"/><path d="M-4 35h44c4 0 4 1 8 1h20c-1 2-1 3-2 3H48c-4 0-4-1-8-1H-4c-2 0-3-1-3-3z" fill="#178580"/><path d="M47 14h5v14h-5zM57 14h5v14h-5z" fill="#C5D2F5"/><path d="M52 14h5v14h-5zM62 14h5v14h-5z" fill="#8FAAEE"/><path d="M46 15c0-5 5-3 7-6 2-4 6-1 6 1 4-2 8 0 8 5-4 4-7 0-10 2s-7 3-11-2z" fill="#FF8FA8"/><path d="M4 34h20" stroke="#7FD1CB" stroke-width="3" stroke-linecap="round"/></g><circle cx="22" cy="14" r="5" fill="#A8DDEB"/><circle cx="12" cy="22" r="3.500" fill="#A8DDEB"/><circle cx="14" cy="9" r="2.500" fill="#A8DDEB"/>"##
        }
        // What is left of the teacher's apple.
        "lost-u17" => {
            r##"<path d="M12 15c4-6 12-6 20-2 8-4 16-4 20 2 2 5-4 8-8 11-3 4-3 12 0 16 4 3 10 5 7 11-4 7-12 8-19 5-7 3-15 2-19-5-3-6 3-8 7-11 3-4 3-12 0-16-4-3-10-6-8-11z" fill="#FFF0C4"/><path d="M42 11c5 0 8 1 10 4 2 5-4 8-8 11-3 4-3 12 0 16 4 3 10 5 7 11-2 4-6 6-10 6-4-14-4-34 1-48z" fill="#E6CB8A"/><path d="M12 15c4-6 12-6 20-2 8-4 16-4 20 2 1 2 0 4-1 5-10 4-28 4-38 0-1-1-2-3-1-5zM13 53c-1-2-1-4 0-5 10 4 28 4 38 0 1 1 1 3 0 5-4 7-12 8-19 5-7 3-15 2-19-5z" fill="#E4332B"/><path d="M42 11c5 0 8 1 10 4 1 2 0 4-1 5l-11 2zM51 48c1 1 1 3 0 5-2 4-6 6-10 6l-1-8z" fill="#B8221F"/><path d="M32 14c0-5 1-9 4-12" stroke="#6B4423" stroke-width="4" fill="none" stroke-linecap="round"/><path d="M36 9c4-6 10-7 15-5-3 6-9 8-15 5z" fill="#6FAF4F"/><path d="M28 32c-2 4-1 7 1 8 2-2 2-5-1-8zM36 32c2 4 1 7-1 8-2-2-2-5 1-8z" fill="#5A2F16"/>"##
        }
        // The band's triangle.
        "lost-u18" => {
            r##"<path d="M30 3v9" stroke="#E4433B" stroke-width="4" stroke-linecap="round"/><path d="M36 53h13c5 0 7-4 5-8L35 16c-2-4-7-4-9 0L6 45c-2 4 0 8 4 8h14" stroke="#8B859E" stroke-width="7" fill="none" stroke-linecap="round"/><path d="M34 14L55 45" stroke="#6E6880" stroke-width="3" stroke-linecap="round"/><path d="M26 17L8 45c-1 2-1 4 1 6" stroke="#D3CFDE" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M20 57l24-25" stroke="#FFC247" stroke-width="4.500" stroke-linecap="round"/><path d="M16 59l6-7" stroke="#FF6B4A" stroke-width="7" stroke-linecap="round"/><path d="M52 23l6-5M55 30l7-2M46 15l3-7" stroke="#1FA6A0" stroke-width="3.500" stroke-linecap="round"/>"##
        }
        // A set of false teeth.
        "lost-u19" => {
            r##"<path d="M4 25C4 11 16 4 32 4s28 7 28 21c0 5-4 7-8 5H12c-4 2-8 0-8-5z" fill="#FF7F92"/><path d="M44 6c10 3 16 9 16 19 0 5-4 7-8 5h-8c3-8 3-16 0-24z" fill="#E55A72"/><path d="M4 40c0-5 4-6 8-4h40c4-2 8-1 8 4 0 12-12 20-28 20S4 52 4 40z" fill="#FF7F92"/><path d="M44 36h8c4-2 8-1 8 4 0 9-7 16-17 19 3-7 3-15 1-23z" fill="#E55A72"/><path d="M9 32c-1-9 2-13 6-13s5 2 5 4c1-4 11-4 12 0 1-4 11-4 12 0 0-2 1-4 5-4s7 4 6 13z" fill="#FFF"/><path d="M11 35h42c0 8-3 11-7 11-2 0-4-1-4-3-1 4-9 4-10 0-1 4-9 4-10 0 0 2-2 3-4 3-4 0-7-3-7-11z" fill="#E7ECF7"/><path d="M20 23v9M32 23v9M44 23v9M22 35v8M32 35v8M42 35v8" stroke="#B4C2E6" stroke-width="2"/><path d="M8 32h48v3H8z" fill="#8E2A40"/><path d="M12 15c3-3 6-5 10-5" stroke="#FFC4CC" stroke-width="3.500" fill="none" stroke-linecap="round"/>"##
        }
        // The rubber stamp of the town hall.
        "lost-u20" => {
            r##"<circle cx="32" cy="12" r="10" fill="#C98F55"/><path d="M36 3a10 10 0 0 1-7 19c8-2 10-11 7-19z" fill="#A06A38"/><path d="M27 20h10l3 16H24z" fill="#C98F55"/><path d="M33 20h4l3 16h-7z" fill="#A06A38"/><path d="M10 40c0-4 2-6 6-6h32c4 0 6 2 6 6v6H10z" fill="#B9814F"/><path d="M44 34h4c4 0 6 2 6 6v6H44z" fill="#8A5A3B"/><path d="M8 45h48v6H8z" fill="#E2553A"/><path d="M4 55h56v7H4z" fill="#F0DDB4"/><path d="M10 58c4-3 6 2 10 0s6 2 10 0 6 2 10 0 8 1 14-1" stroke="#E2553A" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M27 9c0-2 2-3 4-3" stroke="#F0C68C" stroke-width="3" fill="none" stroke-linecap="round"/>"##
        }
        // The end of the sticky tape.
        "lost-u21" => {
            r##"<path d="M30 46h28l3 4-3 4 3 4-3 3H30z" fill="#F2D38A"/><path d="M30 54h29l2 4-3 3H30z" fill="#DDB45C"/><circle cx="29" cy="32" r="27" fill="#F2C35C"/><path d="M38 7a27 27 0 0 1-9 52c16-10 20-36 9-52z" fill="#D9A236"/><circle cx="29" cy="32" r="20" fill="none" stroke="#FBE3A8" stroke-width="2.500"/><circle cx="29" cy="32" r="15" fill="#B9814F"/><circle cx="29" cy="32" r="11" fill="#6B4229"/><path d="M10 26c2-7 6-11 12-13" stroke="#FFF4D6" stroke-width="4" fill="none" stroke-linecap="round"/><path d="M52 40l4-6M58 42l5-3" stroke="#FF6B4A" stroke-width="3" stroke-linecap="round"/>"##
        }
        // A sheep's bell.
        "lost-u22" => {
            r##"<path d="M4 12C14 2 50 2 60 12l-4 9C46 13 18 13 8 21z" fill="#E4433B"/><path d="M46 6c6 1 11 3 14 6l-4 9c-4-3-8-5-13-6z" fill="#B82A26"/><path d="M26 11h12v9H26z" fill="none" stroke="#FFC247" stroke-width="3.500"/><circle cx="32" cy="55" r="6" fill="#8A5A1B"/><path d="M22 21h20c3 0 4 2 5 5l6 27H11l6-27c1-3 2-5 5-5z" fill="#FFC247"/><path d="M38 21h4c3 0 4 2 5 5l6 27H40c2-11 2-22-2-32z" fill="#E8A41F"/><path d="M10 49h44v5H10z" fill="#B97A0C"/><path d="M23 28l-3 14" stroke="#FFF1C2" stroke-width="4.500" stroke-linecap="round"/><circle cx="13" cy="13" r="2" fill="#FFF4DF"/><circle cx="51" cy="13" r="2" fill="#FFF4DF"/>"##
        }
        // Marta's nightcap.
        "lost-u23" => {
            r##"<path d="M12 46C12 22 22 6 38 6c12 0 18 9 18 22l-9 6c-2-5-4-7-6-7 3 6 5 12 5 19z" fill="#4C6BC8"/><path d="M38 6c12 0 18 9 18 22l-9 6c-2-5-4-7-6-7-2-5-6-8-11-10 4-3 7-6 8-11z" fill="#2F4A9E"/><path d="M15 32c8-1 18 0 28 3l2 5c-10-3-22-4-32-2zM22 17c7 0 14 4 19 10l2 4c-8-5-17-8-25-8z" fill="#FFF4DF"/><path d="M44 7c5 2 9 6 11 13l-7 4c-1-6-3-12-9-16z" fill="#FFF4DF"/><circle cx="52" cy="36" r="8" fill="#FFC247"/><path d="M56 29a8 8 0 0 1-9 14c6 0 11-7 9-14z" fill="#E8A41F"/><rect x="6" y="43" width="46" height="14" rx="7" fill="#C5D2F5"/><path d="M42 43h3a7 7 0 0 1 0 14H16c14 0 24-4 26-14z" fill="#9DB2E8"/><path d="M11 8l2 5 5 .5-4 3.500 1 5-4-2.500L7 22l1-5-4-3.500 5-.5z" fill="#FFC247"/>"##
        }
        // The mayor's bow tie.
        "lost-u24" => {
            r##"<path d="M30 27C20 15 9 11 4 15c-4 5-4 29 0 34 5 4 16 0 26-12z" fill="#E4433B"/><path d="M34 27c10-12 21-16 26-12 4 5 4 29 0 34-5 4-16 0-26-12z" fill="#E4433B"/><path d="M4 49c5 4 16 0 26-12v-5C20 40 9 44 2 40c0 4 1 8 2 9zM60 49c-5 4-16 0-26-12v-5c10 8 21 12 28 8 0 4-1 8-2 9z" fill="#B82A26"/><circle cx="12" cy="24" r="3.500" fill="#FFF4DF"/><circle cx="11" cy="37" r="3.500" fill="#FFF4DF"/><circle cx="21" cy="31" r="3" fill="#FFF4DF"/><circle cx="52" cy="24" r="3.500" fill="#FFF4DF"/><circle cx="53" cy="37" r="3.500" fill="#FFF4DF"/><circle cx="43" cy="31" r="3" fill="#FFF4DF"/><rect x="25" y="23" width="14" height="18" rx="5" fill="#FF6B55"/><path d="M34 23c3 0 5 2 5 5v8c0 3-2 5-5 5z" fill="#C8332B"/>"##
        }
        _ => return None,
    })
}
