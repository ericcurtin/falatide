// SPDX-License-Identifier: Apache-2.0
use falatide_core::Lang;

#[cfg(not(target_os = "android"))]
const HELP: &str = "Falatide: a miniature town that teaches languages

Usage: falatide [options]

  --from KEY      The language spoken: en, pt, br or es.
  --to KEY        The language learned.
  --auto          Play by itself.
  --life N        Start with this share of the colour back, 0 to 1.
  --shots LIST    Save pictures after these seconds, such as 3,8.5, then end.
  --out DIR       Where pictures go (default: shots).
  --film N        Save every frame of N seconds as a picture, 30 for each second.
  --size WxH      Window size.
  --scale N       Pixels for each point, as on a phone.
  --pixels N      Millions of pixels for the world, at most.
  --long          Use the longest words, to check the labels.
  --page NAME     Start with a page open: settings, store, plan, way, rest for the title page of who stopped for today,
                  end for the end of a unit, wall for the badges, sheet for what they stand for, badge for a new
                  one, pause for the page between two parts of the exam, exam for its result, or
                  lines for that line by line.
  --place ID      Start in a place: harbour, cafe, market, house, station, school, townhall or island.
  --game NAME     Start with a round: catch, lookout, causeway, counter, odd, talk, echo, letter,
                  checkpoint, tide or exam.
  --unit uNN      Start with a round of this unit.
  --clumsy        Make many mistakes when it plays by itself.
  --hands HOW     Play by itself with real presses: touch, keys, or mouse for a pointer moved from outside.
  --hurry         Touch the picture to go on as soon as possible, with --hands.
  --leave N       Leave the first round after N seconds, and go on with another.
  --turn N        Turn the window from tall to wide and back every N seconds.
  --end N         Head for this ending of a talk, from 1, when it plays by itself.
  --stage N       Start with this stage of a unit, 1 to 8.
  --save DIR      Keep the progress in this folder, also when it plays by itself.
  --phone         Use the models that phones get.
  --holes L,T,R,B Keep so many points free at the edges, as on a phone with a camera hole and bars.
  --pace          Print the slowest frames of every scene.
  --refresh N     Ask the screen of a phone for N pictures a second, 60 without this. 0 leaves it to the phone.
  --new-start     A trial on phones: the first pictures are drawn, but shown only when they come quickly.
  --try A,B       Trials for the first seconds on phones, each alone or together: ahead, sound, own, lift, behind,
                  letters, or hold. --new-start is hold,ahead,sound,own,lift.
  --parts         With --pace: which systems of the engine take long in the first picture.
  --large-tables  Take as much room for the meshes on a phone as on a computer.
  --card          With --pace: how long the graphics card needs for the world and for the interface.
  --version       Print the version.
  --help          Print this help.";

#[derive(bevy::prelude::Resource, Clone, Debug, Default, PartialEq)]
pub struct Args {
    pub from: Option<Lang>,
    pub to: Option<Lang>,
    pub auto: bool,
    pub life: Option<f32>,
    pub shots: Vec<f32>,
    pub out: Option<String>,
    pub film: Option<f32>,
    pub scale: Option<f32>,
    pub size: Option<(u32, u32)>,
    pub pixels: Option<f32>,
    pub long: bool,
    pub page: Option<String>,
    pub place: Option<String>,
    pub game: Option<String>,
    pub unit: Option<String>,
    pub stage: Option<usize>,
    pub end: Option<usize>,
    pub save: Option<String>,
    pub phone: bool,
    pub holes: Option<[f32; 4]>,
    pub clumsy: bool,
    pub hurry: bool,
    pub leave: Option<f32>,
    pub turn: Option<f32>,
    pub hands: Option<String>,
    pub pace: bool,
    pub refresh: Option<f32>,
    pub large_tables: bool,
    pub new_start: bool,
    pub tries: Vec<String>,
    pub parts: bool,
    pub card: bool,
    pub help: bool,
    pub version: bool,
}

impl Args {
    /// Reading arguments is not safe on Android. A debug property carries them there.
    #[cfg(target_os = "android")]
    pub fn read() -> Args {
        use std::ffi::{CStr, c_char};
        let mut value: [c_char; 92] = [0; 92];
        // SAFETY: a value has at most 92 bytes (PROP_VALUE_MAX), its closing zero included.
        let text = unsafe {
            libc::__system_property_get(c"debug.falatide.args".as_ptr(), value.as_mut_ptr());
            CStr::from_ptr(value.as_ptr())
        };
        Args::parse(text.to_string_lossy().split_whitespace().map(String::from))
    }

    #[cfg(not(target_os = "android"))]
    pub fn read() -> Args {
        let args = Args::parse(std::env::args().skip(1));
        let text = match args {
            Args { help: true, .. } => HELP.to_string(),
            Args { version: true, .. } => format!("falatide {}", crate::VERSION),
            _ => return args,
        };
        // Whoever reads this may stop before the end.
        let _ = std::io::Write::write_all(&mut std::io::stdout(), (text + "\n").as_bytes());
        args
    }

    fn parse(mut all: impl Iterator<Item = String>) -> Args {
        let mut a = Args::default();
        while let Some(arg) = all.next() {
            match arg.as_str() {
                "--from" => a.from = all.next().and_then(|k| Lang::from_key(&k)),
                "--to" => a.to = all.next().and_then(|k| Lang::from_key(&k)),
                "--auto" => a.auto = true,
                "--life" => a.life = all.next().and_then(|n| n.parse().ok()),
                "--shots" => {
                    a.shots = all.next().map_or(vec![], |l| l.split(',').filter_map(|n| n.parse().ok()).collect())
                }
                "--film" => a.film = all.next().and_then(|n| n.parse().ok()),
                "--scale" => a.scale = all.next().and_then(|n| n.parse().ok()),
                "--out" => a.out = all.next(),
                "--size" => {
                    a.size = all
                        .next()
                        .and_then(|s| s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))))
                }
                "--pixels" => a.pixels = all.next().and_then(|n| n.parse().ok()),
                "--long" => a.long = true,
                "--page" => a.page = all.next(),
                "--place" => a.place = all.next(),
                "--game" => a.game = all.next(),
                "--unit" => a.unit = all.next(),
                "--leave" => a.leave = all.next().and_then(|n| n.parse().ok()),
                "--turn" => a.turn = all.next().and_then(|n| n.parse().ok()),
                "--clumsy" => a.clumsy = true,
                "--hurry" => a.hurry = true,
                "--hands" => (a.hands, a.auto) = (all.next(), true),
                "--end" => a.end = all.next().and_then(|n| n.parse().ok()),
                "--stage" => a.stage = all.next().and_then(|n| n.parse().ok()),
                "--save" => a.save = all.next(),
                "--phone" => a.phone = true,
                "--holes" => {
                    let all: Vec<f32> =
                        all.next().map_or(vec![], |l| l.split(',').filter_map(|n| n.parse().ok()).collect());
                    a.holes = all.try_into().ok();
                }
                "--pace" => a.pace = true,
                "--refresh" => a.refresh = all.next().and_then(|n| n.parse().ok()),
                "--large-tables" => a.large_tables = true,
                "--new-start" => a.new_start = true,
                "--try" => a.tries = all.next().map_or(vec![], |l| l.split(',').map(String::from).collect()),
                "--parts" => a.parts = true,
                "--card" => a.card = true,
                "--help" | "-h" => a.help = true,
                "--version" | "-V" => a.version = true,
                _ => {}
            }
        }
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_arguments() {
        let a =
            Args::parse("--to es --shots 3,8.5 --size 393x895 --what --pace --new-start".split(' ').map(String::from));
        assert_eq!((a.to, a.size, a.pace, a.new_start), (Some(Lang::Es), Some((393, 895)), true, true));
        assert_eq!(a.shots, [3.0, 8.5]);
    }
}
