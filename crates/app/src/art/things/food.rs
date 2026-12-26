// SPDX-License-Identifier: Apache-2.0
//! What is eaten and drunk, and what it comes in.

pub fn art(id: &str) -> Option<&'static str> {
    Some(match id {
        "coffee" => {
            r##"<ellipse cx="28" cy="53" rx="24" ry="6" fill="#FFC247"/><path d="M46 31h4a6 6 0 0 1 0 13h-7" stroke="#178580" stroke-width="4" fill="none"/><path d="M8 28h40v7c0 12-7 19-20 19S8 47 8 35z" fill="#1FA6A0"/><path d="M36 28h12v7c0 12-7 19-20 19 7-5 8-14 8-26z" fill="#178580"/><ellipse cx="28" cy="28" rx="20" ry="6" fill="#7FD1CB"/><ellipse cx="28" cy="29" rx="17" ry="4.500" fill="#5A3422"/><path d="M20 19c-4-5 4-7 0-13M33 19c-4-5 4-7 0-13" stroke="#9C96AC" stroke-width="3" fill="none" stroke-linecap="round"/><g transform="rotate(-35 50 52)"><ellipse cx="50" cy="52" rx="10" ry="7" fill="#7A4A2E"/><path d="M40 52c6-4 13 4 20 0" stroke="#3E2216" stroke-width="2.500" fill="none"/></g>"##
        }
        "tea" => {
            r##"<ellipse cx="30" cy="54" rx="25" ry="5" fill="#E8A41F"/><path d="M50 30h3a6 6 0 0 1 0 12h-7" stroke="#2F4A9E" stroke-width="4" fill="none"/><path d="M6 27h48c0 16-9 27-24 27S6 43 6 27z" fill="#4C6BC8"/><path d="M42 27h12c0 16-9 27-24 27 8-6 12-15 12-27z" fill="#2F4A9E"/><ellipse cx="30" cy="27" rx="24" ry="7" fill="#C5D2F5"/><ellipse cx="30" cy="28" rx="20" ry="5" fill="#D9822B"/><path d="M22 28c-6-2-8 3-8 8" stroke="#FBF4E6" stroke-width="2" fill="none"/><path d="M8 35h12v14H8z" fill="#FBF4E6"/><path d="M10 46c0-6 3-8 8-8 0 6-3 8-8 8z" fill="#4F8A3A"/><path d="M26 17c-4-5 4-7 0-12M37 17c-4-5 4-7 0-12" stroke="#9C96AC" stroke-width="3" fill="none" stroke-linecap="round"/>"##
        }
        "water" => {
            r##"<ellipse cx="32" cy="55" rx="26" ry="5" fill="#2F86C9"/><path d="M32 4c9 13 18 22 18 33a18 18 0 0 1-36 0C14 26 23 17 32 4z" fill="#4DB3E6"/><path d="M32 4c9 13 18 22 18 33a18 18 0 0 1-18 18c16-14 12-34 0-51z" fill="#2F86C9"/><path d="M21 36c0 6 3 9 7 11" stroke="#FFF" stroke-width="4" fill="none" stroke-linecap="round"/>"##
        }
        "milk" => {
            r##"<path d="M6 23h34v35H6z" fill="#E6EDFB"/><path d="M30 22h10v36H30z" fill="#A9BCEB"/><path d="M13 5h20v7H13z" fill="#2F4A9E"/><path d="M13 12h20l7 11H6z" fill="#4C6BC8"/><path d="M6 27c7-2 10 2 9 7-1 4-6 5-9 3zM19 40c5-4 11 0 10 5-1 4-7 5-11 3-3-2-2-6 1-8zM40 29c-6-1-8 7-3 9l3 1zM6 50c4-2 8 1 8 8H6z" fill="#1B2350"/><path d="M6 23h34v3H6z" fill="#2F4A9E"/><path d="M38 34h21l-3 25H41z" fill="#94CBE8"/><path d="M39 41h19l-2 16H41z" fill="#E6EDFB"/><path d="M52 41h6l-2 16h-6z" fill="#C3CEE6"/>"##
        }
        "juice" => {
            r##"<path d="M30 28L40 4h9" stroke="#1FA6A0" stroke-width="4" fill="none" stroke-linejoin="round"/><path d="M12 18h34l-4 41H16z" fill="#CDE8F3"/><path d="M13 26h32l-3 31H16z" fill="#FF9A2E"/><path d="M35 26h10l-3 31h-9z" fill="#E87B14"/><path d="M19 31l2 19" stroke="#FFD08A" stroke-width="3" stroke-linecap="round"/><circle cx="46" cy="21" r="12" fill="#F0810F"/><circle cx="46" cy="21" r="9.500" fill="#FFE2B0"/><path d="M46 21l-7-3 4-5zM46 21l-1-9 6 1zM46 21l5-7 4 5zM46 21l9 2-4 5zM46 21l2 9-6-1zM46 21l-5 6-4-5z" fill="#FF9A2E"/>"##
        }
        "sugar" => {
            r##"<path d="M12 22l11-6 10 6v12H12z" fill="#EAF0FC"/><path d="M23 28l10-6v12H23z" fill="#A9BADF"/><path d="M32 20l10-6 11 6v14H32z" fill="#EAF0FC"/><path d="M42 26l11-6v14H42z" fill="#A9BADF"/><path d="M22 11l10-6 11 6v12l-11 6-10-6z" fill="#EAF0FC"/><path d="M32 17l11-6v12l-11 6z" fill="#A9BADF"/><path d="M22 11l10 6v12l-10-6z" fill="#CAD7F2"/><path d="M6 32h52c0 14-8 24-26 24S6 46 6 32z" fill="#FF6B4A"/><path d="M46 32h12c0 14-8 24-26 24 9-4 14-12 14-24z" fill="#E2553A"/><path d="M22 54h20l3 5H19z" fill="#E2553A"/><path d="M6 32h52v4H6z" fill="#FFC247"/>"##
        }
        "bread" => {
            r##"<path d="M4 34c0-15 13-22 30-22s26 9 26 21c0 9-4 15-12 15H15C7 48 4 43 4 34z" fill="#C97F3A"/><path d="M4 36c8 6 46 6 56-1-1 8-5 13-12 13H15C8 48 4 43 4 36z" fill="#A8602A"/><path d="M19 17l7 11M31 14l7 12M43 15l6 11" stroke="#FFE2AE" stroke-width="5" stroke-linecap="round"/><path d="M9 57c-3-4-1-8-1-12-4-6 1-12 10-12s14 6 10 12c0 4 2 8-1 12z" fill="#A8602A"/><path d="M11 55c-1-4 0-8 0-11-4-4 0-9 7-9s10 5 7 9c0 3 1 7 0 11z" fill="#FFE9C4"/>"##
        }
        "cake" => {
            r##"<path d="M28 50h8v6h8v4H20v-4h8z" fill="#9C96AC"/><path d="M4 46h56v5H4z" fill="#C9C3D3"/><path d="M10 24h44v22H10z" fill="#F3C98B"/><path d="M42 24h12v22H42z" fill="#DBA765"/><path d="M10 34h44v4H10z" fill="#E4433B"/><path d="M10 24c0-6 8-9 22-9s22 3 22 9v5c0 5-6 5-6 0-1-3-6-3-6 1 0 6-7 6-7 0 0-4-6-4-6 0 0 5-7 4-7-1 0-3-5-3-6 0 0 4-6 4-6-1z" fill="#FF8FA8"/><path d="M42 16c8 1 12 4 12 8v5c0 5-6 5-6 0-1-3-6-3-6 0z" fill="#E86C89"/><path d="M33 9c1-3 3-5 6-5" stroke="#4F8A3A" stroke-width="2.500" fill="none"/><circle cx="32" cy="13" r="6" fill="#D3232F"/><circle cx="30" cy="11" r="1.500" fill="#FFF"/><circle cx="18" cy="19" r="3" fill="#FFF"/><circle cx="46" cy="19" r="3" fill="#FFF"/>"##
        }
        "sandwich" => {
            r##"<path d="M4 32L33 9c2-2 5-2 7 0l20 23z" fill="#C97F3A"/><path d="M10 31L34 13c1-1 3-1 4 0l16 18z" fill="#FFE9C4"/><path d="M4 31h56v7H4z" fill="#FFF3DB"/><path d="M5 38h54v9H5z" fill="#FF8FA8"/><path d="M4 31h56v2H4z" fill="#C97F3A"/><path d="M3 37h58v3c-4 5-7 0-10 2s-7 3-10 0-7 3-10 0-7 3-10 0-6 3-9 1-6 2-9-3z" fill="#6FAF4F"/><path d="M4 46h56v8c0 2-1 3-3 3H7c-2 0-3-1-3-3z" fill="#FFF3DB"/><path d="M4 54h56c0 2-1 4-3 4H7c-2 0-3-2-3-4z" fill="#C97F3A"/><path d="M5 45h54l-9 6-8-4H5z" fill="#FFC247"/>"##
        }
        "cheese" => {
            r##"<path d="M4 34L42 9c10 2 17 11 18 22z" fill="#FFE08A"/><path d="M4 34l56-3v22L4 56z" fill="#FFC247"/><path d="M4 50l56-3v6L4 56z" fill="#E8A41F"/><ellipse cx="18" cy="43" rx="6" ry="5" fill="#C98411"/><ellipse cx="37" cy="47" rx="4" ry="4" fill="#C98411"/><path d="M42 32h12c0 9-12 9-12 0z" fill="#C98411"/><ellipse cx="41" cy="20" rx="6" ry="3" fill="#E8A41F"/><circle cx="52" cy="46" r="2.500" fill="#C98411"/><ellipse cx="26" cy="28" rx="4" ry="2" fill="#E8A41F"/>"##
        }
        "ham" => {
            r##"<path d="M30 9c18-3 30 7 30 20S50 50 34 48z" fill="#B5542F"/><ellipse cx="28" cy="28" rx="21" ry="20" fill="#FFE1DC"/><ellipse cx="28" cy="28" rx="17.500" ry="16.500" fill="#FF8FA0"/><path d="M4 45c0-10 8-16 18-16s18 6 18 15-8 14-18 14S4 54 4 45z" fill="#FFE1DC"/><path d="M8 45c0-8 6-12 14-12s14 4 14 11-6 10-14 10S8 52 8 45z" fill="#F0718A"/><path d="M13 45c3-5 9-6 14-4M18 50c4 1 8 0 11-3" stroke="#FFB9C2" stroke-width="2.500" fill="none" stroke-linecap="round"/><path d="M52 20c3 5 3 11 0 16" stroke="#8E3C1F" stroke-width="3" fill="none" stroke-linecap="round"/>"##
        }
        "butter" => {
            r##"<path d="M3 45h58c0 7-5 11-11 11H14C8 56 3 52 3 45z" fill="#1FA6A0"/><path d="M3 45h58v3H3z" fill="#7FD1CB"/><path d="M22 23l8-8h28l-8 8z" fill="#FFF1A8"/><path d="M50 23l8-8v21l-8 9z" fill="#E8B52F"/><path d="M22 23h28v22H22z" fill="#FFD95C"/><path d="M34 23h16v22H34z" fill="#C5D2F5"/><path d="M34 23l8-8h16l-8 8z" fill="#E7ECF7"/><path d="M50 23l8-8v21l-8 9z" fill="#8FA5E3"/><path d="M34 23l4 5-4 6 4 5-4 6z" fill="#FFD95C"/><path d="M8 40l6-8h13l-6 8z" fill="#FFF1A8"/><path d="M8 40h13v5H8z" fill="#FFD95C"/><path d="M21 40l6-8v5l-6 8z" fill="#E8B52F"/><path d="M27 19h7" stroke="#FFF9D6" stroke-width="2.500" stroke-linecap="round"/>"##
        }
        "cup" => {
            r##"<path d="M44 24h5a10 10 0 0 1 0 21h-6" stroke="#E2553A" stroke-width="6" fill="none"/><path d="M6 18h40v32c0 6-4 9-9 9H15c-5 0-9-3-9-9z" fill="#FF6B4A"/><path d="M35 18h11v32c0 6-4 9-9 9h-8c4-1 6-4 6-9z" fill="#E2553A"/><ellipse cx="26" cy="18" rx="20" ry="8" fill="#FFB9A3"/><ellipse cx="26" cy="19" rx="16" ry="5.500" fill="#A8371F"/><circle cx="20" cy="40" r="6" fill="#FFC247"/>"##
        }
        "glass" => {
            r##"<path d="M12 8h40l-5 47c0 3-2 5-5 5H22c-3 0-5-2-5-5z" fill="#A9D6EA"/><path d="M42 12h10l-5 43c0 3-2 5-5 5h-6z" fill="#7DB9D6"/><path d="M20 20h22l-3 30H23z" fill="#D6EFF8"/><ellipse cx="32" cy="9" rx="20" ry="5" fill="#5E9FC2"/><ellipse cx="32" cy="9.500" rx="16" ry="3" fill="#D6EFF8"/><path d="M21 22l2 24" stroke="#FFF" stroke-width="4" stroke-linecap="round"/>"##
        }
        "glass-of-water" => {
            r##"<path d="M12 5h40l-5 50c0 3-2 5-5 5H22c-3 0-5-2-5-5z" fill="#BFE0F2"/><path d="M15 21h34l-4 34c0 2-1 2-3 2H22c-2 0-3-1-3-2z" fill="#3FA4E0"/><path d="M39 21h10l-4 34c0 2-1 2-3 2h-6z" fill="#2B7FBF"/><ellipse cx="32" cy="21" rx="17" ry="4.500" fill="#8FD3F5"/><path d="M19 9l1 8M22 29l2 20" stroke="#FFF" stroke-width="3.500" stroke-linecap="round"/><circle cx="33" cy="38" r="2.500" fill="#8FD3F5"/><circle cx="38" cy="47" r="2" fill="#8FD3F5"/><circle cx="31" cy="49" r="1.500" fill="#8FD3F5"/>"##
        }
        "spoon" => {
            r##"<g transform="rotate(42 32 32)"><path d="M29 26h6l2 32c0 5-10 5-10 0z" fill="#A9A4BB"/><path d="M32 26h3l2 32c0 2-2 4-5 4z" fill="#827C96"/><ellipse cx="32" cy="14" rx="12" ry="16" fill="#C9C3D3"/><path d="M32-2c7 0 12 7 12 16s-5 16-12 16z" fill="#A9A4BB"/><ellipse cx="32" cy="14" rx="8" ry="11.500" fill="#827C96"/><path d="M27 8c-2 4-2 8 0 12" stroke="#FFF" stroke-width="3" fill="none" stroke-linecap="round"/></g>"##
        }
        "meat" => {
            r##"<path d="M6 33C4 17 19 7 35 8s26 10 25 21-10 12-15 17-13 12-24 10S7 47 6 33z" fill="#F7D9C9"/><path d="M11 33c-1-12 10-20 24-20s21 7 20 15-9 9-14 15-11 9-19 8-10-7-11-18z" fill="#D8343A"/><path d="M41 43c4-6 13-7 14-15 1-5-2-9-7-12 2 12-14 14-18 22-2 5-6 9-13 10 9 7 19 2 24-5z" fill="#AD2230"/><path d="M27 20c-7 2-11 7-11 13M41 19c4 2 5 6 3 9M24 44c5 0 8-2 11-6" stroke="#F7B9B0" stroke-width="3" fill="none" stroke-linecap="round"/><ellipse cx="31" cy="29" rx="7" ry="6" fill="#FFF4E8"/><ellipse cx="31" cy="29" rx="3.500" ry="3" fill="#D99A6E"/>"##
        }
        "fish" => {
            r##"<path d="M44 32l16-15c-3 10-3 20 0 30z" fill="#E2553A"/><path d="M20 18c5-9 16-11 23-9-3 4-3 8-2 13zM24 46c4 7 10 9 16 8-2-4-2-7 0-11z" fill="#E2553A"/><path d="M4 33c6-13 17-18 27-18s18 8 21 17c-3 9-11 18-21 18S10 45 4 33z" fill="#FF8A4A"/><path d="M4 33c12 6 34 8 48-1-3 9-11 18-21 18S10 45 4 33z" fill="#FFC08A"/><path d="M21 20c5 8 5 17 0 25" stroke="#E2553A" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M29 27c3 2 3 6 0 8M37 25c3 3 3 7 0 10" stroke="#E2553A" stroke-width="2.500" fill="none" stroke-linecap="round"/><circle cx="14" cy="29" r="4" fill="#FFF"/><circle cx="13.500" cy="29" r="2" fill="#1B1A2E"/>"##
        }
        "chicken" => {
            r##"<ellipse cx="32" cy="52" rx="28" ry="7" fill="#1FA6A0"/><ellipse cx="32" cy="50" rx="22" ry="4" fill="#7FD1CB"/><path d="M8 40C6 24 18 12 33 12s25 11 23 27c-1 9-10 13-24 13S9 49 8 40z" fill="#D9822B"/><path d="M42 14c10 4 15 13 14 25-1 9-10 13-24 13 12-6 18-20 10-38z" fill="#B5601B"/><path d="M14 47C6 42 8 30 18 30c7 0 10 5 15 11 3 4 1 8-3 9-6 2-11 0-16-3z" fill="#EDA04A"/><path d="M31 42l13-6 3 6-14 7z" fill="#EDA04A"/><path d="M42 36l8-4c1-4 7-4 7 0 4 1 3 7-1 6l-9 4z" fill="#FFF4E8"/><path d="M20 21c4-4 9-5 14-4" stroke="#FFD08A" stroke-width="4" fill="none" stroke-linecap="round"/>"##
        }
        "egg" => {
            r##"<path d="M32 4c10 0 17 14 17 25 0 9-7 15-17 15s-17-6-17-15C15 18 22 4 32 4z" fill="#F6CFA3"/><path d="M32 4c10 0 17 14 17 25 0 9-7 15-17 15 10-8 11-26 0-40z" fill="#DDA673"/><path d="M22 23c1-5 3-8 5-10" stroke="#FFF1DC" stroke-width="4" fill="none" stroke-linecap="round"/><path d="M12 30l7 4 6-4 7 4 7-4 6 4 7-4c0 11-6 17-13 19l4 8c1 2 0 3-2 3H23c-2 0-3-1-2-3l4-8c-7-2-13-8-13-19z" fill="#1FA6A0"/><path d="M39 30l6 4 7-4c0 11-6 17-13 19l4 8c1 2 0 3-2 3h-9c8-8 9-19 7-30z" fill="#178580"/>"##
        }
        "rice" => {
            r##"<path d="M36 26L56 3M42 28L62 8" stroke="#8A5A3B" stroke-width="3" stroke-linecap="round"/><path d="M8 34c0-14 11-20 23-20s23 6 23 20z" fill="#ECF1FC"/><path d="M40 16c9 3 14 9 14 18H40c2-6 2-12 0-18z" fill="#C3CFEA"/><path d="M16 27l3-3M24 22l4 1M22 30l4-1M33 19l3 3M32 28l4 2M41 24l1 4M45 31l3-2M13 32h3" stroke="#8496C4" stroke-width="2.500" stroke-linecap="round"/><path d="M3 33h56c0 14-9 23-20 24H23C12 56 3 47 3 33z" fill="#4C6BC8"/><path d="M46 33h13c0 14-9 23-20 24h-9c10-4 16-12 16-24z" fill="#2F4A9E"/><path d="M3 33h56v4H3z" fill="#8FAAEE"/><path d="M14 47l5-4 5 4 5-4 5 4 5-4" stroke="#FFC247" stroke-width="2.500" fill="none"/><path d="M22 57h18v3H22z" fill="#4C6BC8"/>"##
        }
        "soup" => {
            r##"<path d="M22 17c-4-5 4-7 0-13M34 15c-4-5 4-7 0-13" stroke="#9C96AC" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M3 31h58c0 15-11 26-29 26S3 46 3 31z" fill="#FF6B4A"/><path d="M48 31h13c0 15-11 26-29 26 10-5 16-13 16-26z" fill="#E2553A"/><ellipse cx="32" cy="31" rx="29" ry="10" fill="#FFD9C7"/><ellipse cx="32" cy="32" rx="25" ry="7.500" fill="#F2A530"/><circle cx="20" cy="32" r="3" fill="#6FAF4F"/><circle cx="28" cy="36" r="2.500" fill="#E4433B"/><circle cx="30" cy="29" r="2.500" fill="#4F8A3A"/><path d="M36 33c0-4 4-6 8-5L58 9c2-2 5 0 4 2L49 31c1 4-3 6-6 6s-7-1-7-4z" fill="#B9B3C8"/><path d="M22 57h20v3H22z" fill="#E2553A"/>"##
        }
        "salad" => {
            r##"<path d="M8 34C2 26 6 18 13 19c0-8 9-12 14-7 5-7 15-6 17 1 8-2 14 5 11 12 4 3 3 8 0 10z" fill="#6FAF4F"/><path d="M30 34c-4-8 2-12 6-20 5-3 8 0 8 3 7-2 12 3 9 9 4 3 3 6 0 8z" fill="#4F8A3A"/><path d="M14 33c0-5 0-8-2-11M27 32c1-7 0-12-2-16" stroke="#A9D67E" stroke-width="2.500" fill="none" stroke-linecap="round"/><circle cx="22" cy="29" r="7" fill="#E4433B"/><circle cx="20" cy="27" r="1.500" fill="#FFF"/><circle cx="40" cy="28" r="8" fill="#3E7A2E"/><circle cx="40" cy="28" r="6" fill="#DDF0B4"/><circle cx="38" cy="27" r="1" fill="#6FAF4F"/><circle cx="42" cy="27" r="1" fill="#6FAF4F"/><circle cx="40" cy="30" r="1" fill="#6FAF4F"/><path d="M4 33h56c0 15-10 25-28 25S4 48 4 33z" fill="#B9814F"/><path d="M47 33h13c0 15-10 25-28 25 10-5 15-13 15-25z" fill="#8A5A3B"/><path d="M4 33h56v4H4z" fill="#D9A670"/>"##
        }
        "potato" => {
            r##"<path d="M5 36c-1-12 9-17 19-21s22-7 30 1 7 20 0 28-16 10-28 11S6 48 5 36z" fill="#C2925A"/><path d="M54 16c8 8 7 20 0 28s-16 10-28 11c-9 0-15-3-18-9 20 4 44-6 46-30z" fill="#9A6D3C"/><path d="M26 19c7-3 15-4 18 0s-3 8-10 11-15 5-17 1 2-9 9-12z" fill="#FFE49A"/><path d="M44 19c6-1 10 3 9 8-1 4-7 4-7 0" stroke="#E0B679" stroke-width="5" fill="none" stroke-linecap="round"/><path d="M14 40c2-2 4-2 6 0M29 45c2-2 4-2 6 0M43 37c2-2 4-1 5 1M24 50h2" stroke="#6E4A26" stroke-width="2.500" fill="none" stroke-linecap="round"/>"##
        }
        "tomato" => {
            r##"<path d="M3 36c0-13 10-20 23-20s23 7 23 20-10 21-23 21S3 49 3 36z" fill="#E4332B"/><path d="M38 18c7 3 11 9 11 18 0 13-10 21-23 21 13-8 19-23 12-39z" fill="#B8221F"/><path d="M26 20l-13 5 4-8-6-4 10-1 3-7 5 1 1 6 11 1-7 4 4 8z" fill="#4F8A3A"/><path d="M10 34c0-3 1-5 3-7" stroke="#FF9A8A" stroke-width="4" fill="none" stroke-linecap="round"/><circle cx="47" cy="45" r="15" fill="#B8221F"/><circle cx="47" cy="45" r="12.500" fill="#FF6B55"/><path d="M46 43l-8-3c1-4 4-6 8-6zM49 43v-9c4 1 7 3 8 6zM49 47l8 2c-1 4-4 6-8 7zM46 47v9c-4-1-7-3-8-6z" fill="#FFC9A0"/><path d="M42 39h1M52 39h1M42 51h1M52 51h1" stroke="#E8A41F" stroke-width="2.500" stroke-linecap="round"/>"##
        }
        "onion" => {
            r##"<path d="M32 54l-6 6M32 54v7M32 54l6 6" stroke="#8A5A3B" stroke-width="2.500" stroke-linecap="round"/><path d="M28 4c3 3 5 3 8 0 0 9 3 13 11 17 8 5 11 10 11 17 0 11-12 18-26 18S6 49 6 38c0-7 3-12 11-17 8-4 11-8 11-17z" fill="#D9893A"/><path d="M36 4c0 9 3 13 11 17 8 5 11 10 11 17 0 11-12 18-26 18 16-10 14-33 4-52z" fill="#B0621F"/><path d="M30 14c-9 9-14 16-14 25 0 6 3 11 8 14M33 14c-3 10-3 28-1 41M36 14c7 9 12 16 12 25 0 6-3 11-7 14" stroke="#F7BF77" stroke-width="2.500" fill="none"/>"##
        }
        "apple" => {
            r##"<path d="M32 19c6-6 26-6 26 13 0 14-9 27-17 27-4 0-6-2-9-2s-5 2-9 2C15 59 6 46 6 32c0-19 20-19 26-13z" fill="#E4332B"/><path d="M45 16c7 1 13 6 13 16 0 14-9 27-17 27-4 0-6-2-9-2 14-4 22-22 13-41z" fill="#B8221F"/><path d="M32 21c-1-7 0-12 4-16" stroke="#6B4423" stroke-width="4" fill="none" stroke-linecap="round"/><path d="M36 13c2-8 9-10 17-9-1 8-8 12-17 9z" fill="#6FAF4F"/><path d="M13 32c0-5 2-8 6-9" stroke="#FFB0A3" stroke-width="4.500" fill="none" stroke-linecap="round"/><path d="M26 20c4 3 8 3 12 0" stroke="#8E1716" stroke-width="3" fill="none" stroke-linecap="round"/>"##
        }
        "orange" => {
            r##"<circle cx="27" cy="29" r="23" fill="#FF9A2E"/><path d="M37 8a23 23 0 0 1-10 44c14-10 18-28 10-44z" fill="#E5770E"/><path d="M27 10c2-6 9-8 16-5-2 6-9 9-16 5z" fill="#4F8A3A"/><path d="M12 27c1-4 3-7 6-9" stroke="#FFD59A" stroke-width="4" fill="none" stroke-linecap="round"/><circle cx="44" cy="43" r="17" fill="#E5770E"/><circle cx="44" cy="43" r="14" fill="#FFEBC7"/><path d="M44 41l-6-10c4-2 8-2 12 0zM46 42l6-10c3 2 5 6 5 10zM46 44h11c0 4-2 8-5 10zM44 45l6 10c-4 2-8 2-12 0zM42 44l-6 10c-3-2-5-6-5-10zM42 42H31c0-4 2-8 5-10z" fill="#FF9A2E"/>"##
        }
        "banana" => {
            r##"<path d="M46 6l6-2 3 8c8 22-10 44-34 46-10 1-17-3-17-7s7-4 14-7c16-7 26-18 28-38z" fill="#FFD43B"/><path d="M55 12c8 22-10 44-34 46-10 1-17-3-17-7 26 4 48-10 51-39z" fill="#E8A41F"/><path d="M46 6l6-2 3 8-9 2z" fill="#7A5A24"/><path d="M4 51c0-2 2-3 5-4l1 7c-4-1-6-2-6-3z" fill="#7A5A24"/><path d="M44 26c-4 10-10 16-18 20" stroke="#FFF1A8" stroke-width="3.500" fill="none" stroke-linecap="round"/>"##
        }
        "lemon" => {
            r##"<g transform="rotate(-24 32 34)"><path d="M3 34c3 0 5-2 7-6 4-8 12-13 22-13s18 5 22 13c2 4 4 6 7 6s0 7-3 8-3 1-5 4c-5 6-12 9-21 9s-17-4-21-10c-2-3-3-4-5-4s-6-7-3-7z" fill="#FFDD3C"/><path d="M61 34c3 0 0 7-3 8s-3 1-5 4c-5 6-12 9-21 9s-17-4-21-10c18 6 38 2 43-17 2 4 4 6 7 6z" fill="#E8B41F"/><path d="M18 28c3-4 7-6 12-6" stroke="#FFF7C2" stroke-width="4" fill="none" stroke-linecap="round"/><path d="M26 41h1M35 38h1M41 31h1M33 46h1M44 42h1" stroke="#C99212" stroke-width="2.500" stroke-linecap="round"/></g><path d="M50 18c-6-6-5-12 1-16 8 4 8 11-1 16z" fill="#4F8A3A"/>"##
        }
        "chocolate" => {
            r##"<g transform="rotate(14 32 32) translate(2 2) scale(.94)"><path d="M14 3h9l3 4 5-3 5 3 5-4h9v36H14z" fill="#6B3A22"/><path d="M41 3h9v36h-9z" fill="#4A2413"/><path d="M17 9h13v11H17zM34 9h13v11H34zM17 24h13v11H17zM34 24h13v11H34z" fill="#8E5233"/><path d="M17 17h13v3H17zM34 17h13v3H34zM17 32h13v3H17zM34 32h13v3H34z" fill="#4A2413"/><path d="M12 35l5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4v6H12z" fill="#D8D3E2"/><path d="M12 38h40v24H12z" fill="#FF6B4A"/><path d="M42 38h10v24H42z" fill="#E2553A"/><path d="M12 45h40v10H12z" fill="#FFC247"/></g>"##
        }
        "ice-cream" => {
            r##"<path d="M14 29h36L34 60c-1 2-3 2-4 0z" fill="#E0A458"/><path d="M38 29h12L34 60c-1 1-2 1-2 1z" fill="#C07F35"/><path d="M19 38l16 16M26 30l14 15M45 38L29 54M38 30L24 45" stroke="#A8662A" stroke-width="2"/><path d="M12 27c0-9 7-14 14-14s14 5 14 14c0 5-4 6-7 3-3 4-7 4-9 0-4 4-12 3-12-3z" fill="#FF8FA8"/><path d="M28 27c0-9 5-13 12-13s13 5 13 13c0 6-8 7-12 3-4 4-13 3-13-3z" fill="#FFF1C9"/><path d="M44 15c5 2 9 6 9 12 0 6-8 7-12 3 5-3 6-9 3-15z" fill="#E8CF92"/><path d="M19 15c0-7 6-12 13-12s13 5 13 12c0 5-6 5-8 2-3 4-8 4-10 0-3 3-8 3-8-2z" fill="#7A4A2E"/><path d="M36 4c5 2 9 6 9 11 0 5-6 5-8 2 3-3 2-9-1-13z" fill="#5A3422"/>"##
        }
        "wine" => {
            r##"<path d="M10 4h10v14c0 4 6 6 6 13v26c0 2-1 3-3 3H7c-2 0-3-1-3-3V31c0-7 6-9 6-13z" fill="#3F7D54"/><path d="M15 4h5v14c0 4 6 6 6 13v26c0 2-1 3-3 3h-8z" fill="#2C5F3E"/><path d="M9 3h12v8H9z" fill="#B8223A"/><path d="M4 35h22v15H4z" fill="#FBF4E6"/><path d="M11 42a4 4 0 1 1 8 0 4 4 0 1 1-8 0z" fill="#7A3E8E"/><path d="M28 16h30c2 16-3 25-12 27v11h9v5H31v-5h9V43c-9-2-14-11-12-27z" fill="#BFE0F2"/><path d="M29 25h28c-1 9-5 15-14 15s-13-6-14-15z" fill="#B8223A"/><path d="M48 25h9c-1 9-5 15-14 15 4-4 5-9 5-15z" fill="#861429"/><path d="M33 20c0 6 1 10 3 13" stroke="#FFF" stroke-width="2.500" fill="none" stroke-linecap="round"/>"##
        }
        "beer" => {
            r##"<path d="M44 26h7c4 0 7 3 7 7v10c0 4-3 7-7 7h-7" stroke="#9CCBE0" stroke-width="6" fill="none"/><path d="M8 18h38v36c0 3-2 6-5 6H13c-3 0-5-3-5-6z" fill="#F2A71B"/><path d="M36 18h10v36c0 3-2 6-5 6h-9c3-2 4-4 4-8z" fill="#CC7F0E"/><path d="M17 32v20M27 32v20" stroke="#FFD779" stroke-width="4.500" stroke-linecap="round"/><path d="M5 19c-1-6 4-9 8-8 2-7 11-9 15-4 5-4 12-1 13 4 6 0 9 5 7 10-2 4-6 4-8 3 0 6-8 7-9 1-4 3-8 2-10-1-3 5-10 4-10-1-3 0-6-1-6-4z" fill="#FFEFC4"/><path d="M41 11c6 0 9 5 7 10-2 4-6 4-8 3 0 6-8 7-9 1 7-1 11-7 10-14z" fill="#E9CE93"/>"##
        }
        "bottle" => {
            r##"<path d="M26 10h12v11c0 6 9 8 9 18v17c0 3-2 5-5 5H22c-3 0-5-2-5-5V39c0-10 9-12 9-18z" fill="#3FB58C"/><path d="M33 10h5v11c0 6 9 8 9 18v17c0 3-2 5-5 5h-9c5-3 6-9 6-20 0-12-6-15-6-31z" fill="#27906C"/><path d="M27 3h10v9H27z" fill="#C98F55"/><path d="M24 12h16v5H24z" fill="#27906C"/><path d="M23 40v12M30 21c-1 5-4 7-6 11" stroke="#C9F2DF" stroke-width="3.500" fill="none" stroke-linecap="round"/>"##
        }
        "bag" => {
            r##"<path d="M22 26V15a10 10 0 0 1 20 0v11" stroke="#8A5A3B" stroke-width="4" fill="none"/><path d="M9 20h46l3 36c0 2-1 4-4 4H10c-3 0-4-2-4-4z" fill="#FF6B4A"/><path d="M45 20h10l3 36c0 2-1 4-4 4H42c4-1 5-3 5-6z" fill="#E2553A"/><circle cx="22" cy="27" r="3" fill="#8A5A3B"/><circle cx="42" cy="27" r="3" fill="#8A5A3B"/><path d="M12 42c6-6 7 4 13 0s7 4 13 0 7 4 13-2v8c-6 6-7-4-13 0s-7-4-13 0-7-4-13 0z" fill="#FFC247"/>"##
        }
        "box" => {
            r##"<path d="M4 28l28 9v23L7 51c-2-1-3-2-3-4z" fill="#D9A262"/><path d="M60 28l-28 9v23l25-9c2-1 3-2 3-4z" fill="#A87238"/><path d="M4 28l28-10 28 10-28 9z" fill="#6E4522"/><path d="M4 28l28-10-7-10L2 17z" fill="#E8B878"/><path d="M60 28L32 18l7-10 23 9z" fill="#C98F4C"/><path d="M4 28l28 9-6 9L1 36z" fill="#F0C68C"/><path d="M60 28l-28 9 6 9 25-10z" fill="#C98F4C"/>"##
        }
        "packet" => {
            r##"<path d="M12 4l4 3 4-3 4 3 4-3 4 3 4-3 4 3 4-3 4 3 4-3v7c-3 14-3 28 0 42v7l-4-3-4 3-4-3-4 3-4-3-4 3-4-3-4 3-4-3-4 3v-7c3-14 3-28 0-42z" fill="#1FA6A0"/><path d="M42 5l2-1 4 3 4-3v7c-3 14-3 28 0 42v7l-4-3-4 3-2-1c-4-18-4-36 0-54z" fill="#178580"/><path d="M12 11h40v4H12zM12 49h40v4H12z" fill="#FFC247"/><circle cx="32" cy="32" r="13" fill="#A8602A"/><circle cx="32" cy="31" r="12" fill="#E0A458"/><circle cx="27" cy="27" r="2.500" fill="#5A3422"/><circle cx="36" cy="26" r="2.500" fill="#5A3422"/><circle cx="32" cy="33" r="2.500" fill="#5A3422"/><circle cx="39" cy="34" r="2" fill="#5A3422"/><circle cx="26" cy="36" r="2" fill="#5A3422"/>"##
        }
        "carrot" => {
            r##"<path d="M44 20c-6-6-6-12-2-16 5 2 6 7 4 13 0-8 5-14 12-13 2 7-3 12-10 14 6-3 12-1 13 4-4 5-11 5-16-1z" fill="#4F8A3A"/><path d="M33 17c5-5 14 3 13 12C40 42 24 53 6 60c-2 1-3-1-3-2C10 40 21 24 33 17z" fill="#FF8A2B"/><path d="M46 25c1 1 0 3 0 4C40 42 24 53 6 60c-1 0-2 0-3-1 20-10 34-20 43-34z" fill="#DE6A12"/><path d="M28 23l7 6M19 34l6 5M27 40l5 4M13 46l4 3" stroke="#B9500A" stroke-width="2.500" stroke-linecap="round"/>"##
        }
        "grape" => {
            r##"<path d="M32 18c0-6 2-10 6-14" stroke="#8A5A3B" stroke-width="4" fill="none" stroke-linecap="round"/><path d="M33 13C24 2 12 4 8 12c3 0 3 3 2 6 6-1 7 2 7 5 8 0 13-4 16-10z" fill="#6FAF4F"/><g fill="#5E2C70"><circle cx="50" cy="26" r="8"/><circle cx="44" cy="37" r="8"/><circle cx="37" cy="48" r="8"/></g><g fill="#8E4BA6"><circle cx="16" cy="27" r="8"/><circle cx="33" cy="25" r="8"/><circle cx="24" cy="38" r="8"/></g><g fill="#7A3E8E"><circle cx="41" cy="28" r="7"/><circle cx="25" cy="28" r="7"/><circle cx="34" cy="38" r="8"/><circle cx="28" cy="48" r="7.500"/><circle cx="33" cy="56" r="6"/></g><path d="M13 25l2-2M30 22l2-2M21 36l2-2M31 35l2-2M26 46l1-1" stroke="#E3B8F0" stroke-width="3" stroke-linecap="round"/>"##
        }
        "strawberry" => {
            r##"<path d="M10 22c8-8 36-8 44 0 6 12-10 35-22 39C20 57 4 34 10 22z" fill="#E4332B"/><path d="M46 17c4 1 6 3 8 5 6 12-10 35-22 39 12-12 18-28 14-44z" fill="#B8221F"/><path d="M32 22l-9 8-1-8-14 2 8-9c4-4 10-5 14-5l-2-6h7l-1 6c5 0 10 1 14 5l8 9-14-2-1 8z" fill="#4F8A3A"/><path d="M17 31v2M25 36v2M34 32v2M43 33v2M21 43v2M31 45v2M40 43v2M34 54v1" stroke="#FFE08A" stroke-width="3" stroke-linecap="round"/>"##
        }
        "sardine" => {
            r##"<path d="M8 25c-6-10-2-21 10-21h28c12 0 16 11 10 21z" fill="#A9A4BB"/><path d="M14 9h36" stroke="#E9E6F0" stroke-width="3" stroke-linecap="round"/><rect x="3" y="22" width="58" height="37" rx="17" fill="#E8A41F"/><rect x="3" y="22" width="58" height="31" rx="15.500" fill="#FFC247"/><rect x="7" y="26" width="50" height="23" rx="11.500" fill="#A8371F"/><path d="M49 37l10-9c1 6 1 13 0 18z" fill="#6E8FB8"/><path d="M3 38c8-9 20-12 30-10 9 1 14 5 18 9-6 7-14 10-24 10S8 45 3 38z" fill="#DCE6F2"/><path d="M3 38c8-9 20-12 30-10 9 1 14 5 18 9-14-3-32-4-48 1z" fill="#3E6496"/><path d="M17 32c3 4 3 8 0 12" stroke="#6E8FB8" stroke-width="2.500" fill="none"/><circle cx="11" cy="37" r="2.200" fill="#1B1A2E"/><path d="M24 39h1M31 39h1M38 39h1" stroke="#3E6496" stroke-width="3" stroke-linecap="round"/>"##
        }
        "basket" => {
            r##"<path d="M10 32C10 8 20 5 32 5s22 3 22 27" stroke="#8A5A3B" stroke-width="5" fill="none"/><path d="M7 32h50l-5 24c-1 3-3 4-5 4H17c-2 0-4-1-5-4z" fill="#D9A262"/><path d="M46 32h11l-5 24c-1 3-3 4-5 4h-7c4-8 6-18 6-28z" fill="#B9814F"/><path d="M14 40h8M30 40h8M46 40h7M20 47h8M36 47h8M16 54h8M32 54h8" stroke="#8A5A3B" stroke-width="4" stroke-linecap="round"/><rect x="3" y="28" width="58" height="8" rx="4" fill="#B9814F"/><path d="M8 32h4M18 32h4M28 32h4M38 32h4M48 32h4" stroke="#F0C68C" stroke-width="3" stroke-linecap="round"/>"##
        }
        "olive" => {
            r##"<path d="M8 6c14 2 28 6 40 18" stroke="#8A5A3B" stroke-width="3.500" fill="none" stroke-linecap="round"/><path d="M24 9C26 1 38 0 50 4 44 13 32 15 24 9zM14 9c-9 3-12 12-10 23 9-3 13-14 10-23z" fill="#4F8A3A"/><path d="M42 18c5-5 13-4 19 2-6 5-14 4-19-2z" fill="#6FAF4F"/><path d="M24 11v14M46 23v8" stroke="#8A5A3B" stroke-width="3"/><g transform="rotate(12 24 42)"><ellipse cx="24" cy="42" rx="14" ry="18" fill="#9DB53A"/><path d="M24 24c8 0 14 8 14 18s-6 18-14 18c9-9 9-26 0-36z" fill="#72872A"/><circle cx="23" cy="54" r="5" fill="#E4433B"/><path d="M15 38c0-3 1-6 3-8" stroke="#DDEB9A" stroke-width="3.500" fill="none" stroke-linecap="round"/></g><ellipse cx="48" cy="43" rx="10" ry="13" fill="#5E3466"/><path d="M48 30c6 0 10 6 10 13s-4 13-10 13c6-7 6-19 0-26z" fill="#42204A"/><path d="M42 41c0-3 1-4 2-6" stroke="#B88AC4" stroke-width="3" stroke-linecap="round"/>"##
        }
        _ => return None,
    })
}
