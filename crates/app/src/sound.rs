// SPDX-License-Identifier: Apache-2.0
//! Voices and effects through Web Audio. Voices arrive as plain samples, so no codec is needed in
//! the web view, and effects are made of a few oscillators.

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dioxus::desktop as shell;
#[cfg(any(target_os = "android", target_os = "ios"))]
use dioxus::mobile as shell;
use dioxus::prelude::*;
use falatide_core::Lang;

const SETUP: &str = r#"
window.fala = (() => {
  let ctx, voice, turn = 0;
  const get = () => {
    ctx ??= new (window.AudioContext || window.webkitAudioContext)();
    if (ctx.state !== 'running') ctx.resume();
    return ctx;
  };
  const stop = () => { turn++; if (voice) { try { voice.stop(); } catch (e) {} voice = null; } };
  const tone = (at, from, to, long, kind, loud) => {
    const c = get(), o = c.createOscillator(), g = c.createGain(), t = c.currentTime + at;
    o.type = kind; o.frequency.setValueAtTime(from, t); o.frequency.exponentialRampToValueAtTime(to, t + long);
    g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(loud, t + 0.012);
    g.gain.exponentialRampToValueAtTime(0.0001, t + long);
    o.connect(g).connect(c.destination); o.start(t); o.stop(t + long + 0.02);
  };
  const splash = (loud, long) => {
    const c = get(), b = c.createBuffer(1, c.sampleRate * long, c.sampleRate), d = b.getChannelData(0);
    for (let i = 0; i < d.length; i++) d[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / d.length, 2.5);
    const s = c.createBufferSource(), f = c.createBiquadFilter(), g = c.createGain();
    s.buffer = b; f.type = 'lowpass'; f.frequency.value = 1400; g.gain.value = loud;
    s.connect(f).connect(g).connect(c.destination); s.start();
  };
  const fx = {
    tap: () => tone(0, 520, 440, 0.05, 'sine', 0.08),
    right: (n) => { const f = 523 * Math.pow(2, Math.min(n, 12) / 12); tone(0, f, f, 0.12, 'triangle', 0.16); tone(0.07, f * 1.5, f * 1.5, 0.22, 'triangle', 0.14); },
    wrong: () => { tone(0, 233, 175, 0.24, 'triangle', 0.13); splash(0.05, 0.25); },
    splash: () => splash(0.16, 0.5),
    win: () => [523, 659, 784, 1047, 1319].forEach((f, i) => tone(i * 0.09, f, f, 0.32, 'triangle', 0.13)),
  };
  return {
    stop, fx: (name, n) => fx[name]?.(n || 0),
    say: async (url) => {
      stop(); const mine = turn;
      try {
        const answer = await fetch(url); if (!answer.ok) return;
        const raw = new Int16Array(await answer.arrayBuffer());
        if (mine !== turn || !raw.length) return;
        const c = get(), b = c.createBuffer(1, raw.length, 24000), d = b.getChannelData(0);
        for (let i = 0; i < raw.length; i++) d[i] = raw[i] / 32768;
        voice = c.createBufferSource(); voice.buffer = b; voice.connect(c.destination); voice.start();
      } catch (e) { console.warn('voice', e); }
    },
  };
})();
document.addEventListener('visibilitychange', () => { if (document.hidden) window.fala.stop(); });
"#;

/// Serves voices to the page as `/voice/LANG/SPEED/ID` and sets the player up.
pub fn use_sound() {
    shell::use_asset_handler("voice", |request, responder| {
        let path = request.uri().path().to_string();
        std::thread::spawn(move || {
            let samples = clip(&path).unwrap_or_default();
            let status = if samples.is_empty() { 404 } else { 200 };
            let body: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
            let response = shell::wry::http::Response::builder()
                .status(status)
                .header("Content-Type", "application/octet-stream")
                .header("Access-Control-Allow-Origin", "*")
                .body(body);
            if let Ok(response) = response {
                responder.respond(response);
            }
        });
    });
    use_hook(|| {
        document::eval(SETUP);
    });
}

fn clip(path: &str) -> Option<Vec<i16>> {
    let mut parts = path.trim_start_matches('/').strip_prefix("voice/")?.splitn(3, '/');
    let (lang, speed, id) = (Lang::from_key(parts.next()?)?, parts.next()?, parts.next()?);
    voice(lang, id, speed == "slow")
}

fn voice(_lang: Lang, _id: &str, _slow: bool) -> Option<Vec<i16>> {
    None
}

/// Whether the voices of a language are built in.
pub fn has_voice(_lang: Lang) -> bool {
    false
}

pub fn say(lang: Lang, id: &str, slow: bool) {
    let speed = if slow { "slow" } else { "normal" };
    document::eval(&format!("window.fala?.say('/voice/{}/{speed}/{id}');", lang.key()));
}

pub fn stop() {
    document::eval("window.fala?.stop();");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Tap,
    /// Rises with the number of right answers in a row.
    Right(u32),
    Wrong,
    Splash,
    Win,
}

pub fn effect(effect: Effect) {
    let (name, n) = match effect {
        Effect::Tap => ("tap", 0),
        Effect::Right(n) => ("right", n),
        Effect::Wrong => ("wrong", 0),
        Effect::Splash => ("splash", 0),
        Effect::Win => ("win", 0),
    };
    document::eval(&format!("window.fala?.fx('{name}', {n});"));
}
