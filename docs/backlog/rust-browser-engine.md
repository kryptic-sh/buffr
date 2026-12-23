# A browser engine in Rust, from scratch

2026-12-23

The owner's idea, for later, not scheduled: a browser engine in Rust written
from scratch and driven by the shared browser and JavaScript test suites. buffr
stays on CEF meanwhile. Everything here comes from discussion, not from a
prototype or a measurement; re-check each project's state first.

- **Test suites as the scoreboard, in three layers:** Test262 for the language;
  a chosen subset of web-platform-tests, ordered by what real sites use
  (Chrome's usage stats on chromestatus.com, the Interop project's focus areas),
  since no browser passes all of it and subtests are not weighted by importance;
  and our own real-site suite that records popular sites, replays them in
  Chromium and in the new engine, and compares layout, console errors and
  screenshots. The third is the one that measures "works on 99% of websites".
- **What the suites do not cover:** speed, memory use, long-run stability,
  sandboxing and site isolation, user-agent sniffing, bot checks, and DRM
  (Widevine is proprietary and licensed).
- **Possible first target:** documents (articles, docs, wikis) with little or no
  JavaScript, with buffr handing heavier pages to CEF.
- **Decide early:** how the DOM is stored. An arena with node IDs is the usual
  answer in Rust, but it has to fit the JavaScript engine's garbage collector.

Open, the owner's call:

- Write everything, or write the DOM, layout and glue on existing crates
  (`html5ever`, Stylo, `parley`, `vello`/`wgpu`, `rustls`). The second is much
  faster to something usable; Blitz is built roughly this way.
- JavaScript: Boa is pure Rust but an interpreter, far slower than V8 on heavy
  sites; SpiderMonkey, V8 and JavaScriptCore are fast but C++; our own engine is
  a long project in itself.
- Whether it lives in this repository or its own.

Considered: porting Chromium to Rust (advised against: tens of millions of lines
that change daily), and building on Servo (the shorter path, but the owner
prefers from scratch). Running `servoshell` on everyday sites is still a cheap
way to see how far an existing Rust engine gets.

Recommendation (not an answer): existing crates and JavaScript engine, faster to
something usable though against the owner's from-scratch preference, in its own
repository: buffr drives engines through the `BrowserEngine` trait.
