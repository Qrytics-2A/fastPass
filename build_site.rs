//! Generate the GitHub Pages edition with `rustc --edition=2024 build_site.rs -o /tmp/fastpass-site && /tmp/fastpass-site`.
mod guides;
mod simulation;
use guides::{GROUPS, GUIDES, PLATFORMS};
use std::{fmt::Write, fs};

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn main() -> std::io::Result<()> {
    let mut html = String::from(
        r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="description" content="Step-by-step guides to PC security, memory, storage, and game FPS."><title>fastPass — Desktop field guide</title>
<style>
:root{--cds-background:#f4f4f4;--cds-layer:#fff;--cds-text-primary:#161616;--cds-text-secondary:#525252;--cds-border-subtle:#c6c6c6;--cds-link-primary:#0043ce;--cds-interactive:#0f62fe;--navy:#16253f}*{box-sizing:border-box}body{margin:0;background:var(--cds-background);color:var(--cds-text-primary);font:1rem/1.55 'IBM Plex Sans','Segoe UI',sans-serif}a{color:var(--cds-link-primary)}a:focus-visible,summary:focus-visible{outline:3px solid var(--cds-interactive);outline-offset:3px}.wrap{width:min(1100px,calc(100% - 2.5rem));margin-inline:auto}.bar{background:#161616;color:white}.bar .wrap{min-height:3.5rem;display:flex;align-items:center;justify-content:space-between;gap:1rem}.bar a{color:white}.brand{display:flex;align-items:center;gap:.7rem;font-weight:600}.mark{background:#0f62fe;padding:.3rem .55rem;font:700 .85rem ui-monospace,monospace}.eyebrow,.meta{font:600 .76rem/1.4 'IBM Plex Mono',ui-monospace,monospace;letter-spacing:.055em;text-transform:uppercase}.eyebrow{color:var(--cds-link-primary)}.hero{padding:clamp(2rem,7vw,5rem) 0 2.2rem;border-bottom:1px solid var(--cds-border-subtle);background:white}.hero h1{font-size:clamp(2.4rem,7vw,5.4rem);line-height:1.03;letter-spacing:-.052em;font-weight:600;margin:.25em 0}.hero p:not(.eyebrow){max-width:41rem;color:var(--cds-text-secondary);font-size:1.12rem}.jump{display:flex;flex-wrap:wrap;gap:.5rem;margin-top:1.5rem}.jump a{border:1px solid var(--cds-border-subtle);padding:.45rem .8rem;text-decoration:none}.jump a:hover,.directory a:hover{background:#e8f1ff}.workspace{display:grid;grid-template-columns:minmax(12rem,1fr) minmax(0,3fr);gap:2rem;align-items:start;padding-block:2rem}.directory{position:sticky;top:1rem}.directory a{display:block;padding:.38rem .5rem;text-decoration:none;border-left:2px solid #a8a8a8;color:#0043ce;font-size:.91rem}.directory a:hover{border-left-color:var(--cds-interactive)}.directory p{margin:.75rem 0 .25rem}.chapter{margin-bottom:2.3rem}.chapter h2{font-size:2rem;letter-spacing:-.025em;font-weight:500;margin:0 0 .5rem}.guide{background:#fff;border:1px solid var(--cds-border-subtle);margin:.55rem 0;scroll-margin-top:1rem}.guide:target,.guide[open]{border-color:#0f62fe}.guide>summary{padding:1rem 1.1rem;cursor:pointer;color:var(--cds-link-primary)}.guide>summary:hover{background:#edf5ff}.title{font-weight:650;font-size:1.15rem;color:var(--cds-text-primary)}.guide>summary .meta{display:inline-block;margin-left:.55rem;color:#525252}.desc{display:block;margin:.3rem 0 0 1.1rem;color:#525252}.body{padding:.25rem clamp(.85rem,4vw,1.4rem) 1.3rem}.step{margin:1rem 0;padding:1rem 0;border-top:1px solid #e0e0e0}.step h3{display:flex;gap:.65rem;align-items:baseline;font-size:1.16rem;margin:0 0 .6rem}.step p{margin:.75rem 0 0}.step strong{color:#0043ce}.route{background:var(--navy);color:white;padding:.9rem;margin:.7rem 0}.route ol{list-style:none;display:flex;gap:.45rem;flex-wrap:wrap;margin:.6rem 0 0;padding:0}.route li{background:#243654;padding:.32rem .6rem}.route li:last-child{background:#d0e2ff;color:#001d6c}.route:hover li,.route:focus-within li{animation:route .7s both;animation-delay:calc(var(--i) * .16s)}@keyframes route{0%,100%{opacity:1}50%{opacity:.52}}.note{font-size:.89rem;color:#525252}.footer{border-top:1px solid #c6c6c6;padding:1.5rem 0;color:#525252}.skip{position:absolute;left:-9999px}.skip:focus{left:.5rem;top:.5rem;padding:.4rem;background:white;z-index:1}@media(max-width:740px){.workspace{grid-template-columns:1fr;gap:1.4rem}.directory{display:none}.guide>summary .meta{display:block;margin:.25rem 0 0 1.1rem}.bar .wrap{min-height:3rem}.desc{margin-top:.4rem}}@media(prefers-reduced-motion:reduce){*,*::before,*::after{animation:none!important}}
/*SIMULATION_CSS*/</style><link rel="stylesheet" href="./field-guide.css"></head><body><a class="skip" href="#guides">Skip to guides</a><header class="bar"><div class="wrap"><div class="brand"><span class="mark" aria-hidden="true">FP</span> fastPass</div><a href="https://github.com/Qrytics-2A/fastPass">Desktop app &amp; source ↗</a></div></header><section class="hero"><div class="wrap"><p class="eyebrow">Desktop field guide / web edition</p><h1>Know what to change.</h1><p>Check for malware, find what’s using RAM or storage, and tune game settings one step at a time. Follow the instructions at your own pace. Real screen captures are labeled; other steps use illustrations.</p><nav class="jump" aria-label="Topics">"##,
    );
    html = html.replace("/*SIMULATION_CSS*/", simulation::CSS);
    for (i, name) in GROUPS.iter().enumerate().skip(1) {
        write!(html, r##"<a href="#topic-{i}">{}</a>"##, escape(name)).unwrap();
    }
    html.push_str("</nav></div></section><div class=\"wrap workspace\"><nav class=\"directory\" aria-label=\"Guide index\"><span class=\"eyebrow\">Guide index</span>");
    for (group, name) in GROUPS.iter().enumerate().skip(1) {
        write!(html, "<p class=\"meta\">{}</p>", escape(name)).unwrap();
        for (i, g) in GUIDES.iter().enumerate().filter(|(_, g)| g.group == group) {
            write!(html, "<a href=\"#guide-{i}\">{}</a>", escape(g.title)).unwrap();
        }
    }
    html.push_str("</nav><main id=\"guides\" tabindex=\"-1\">");
    for (group, name) in GROUPS.iter().enumerate().skip(1) {
        write!(
            html,
            "<section class=\"chapter\" id=\"topic-{group}\"><h2>{}</h2>",
            escape(name)
        )
        .unwrap();
        for (i, g) in GUIDES.iter().enumerate().filter(|(_, g)| g.group == group) {
            let os = if g.os == 0 {
                "Windows / macOS"
            } else {
                PLATFORMS[g.os]
            };
            let open = if i == 0 { " open" } else { "" };
            write!(html, "<details class=\"guide\" id=\"guide-{i}\"{open}><summary><span class=\"title\">{}</span><span class=\"meta\">{} · {} steps</span><span class=\"desc\">{}</span></summary><div class=\"body\">",escape(g.title),escape(os),g.steps.len(),escape(g.summary)).unwrap();
            for (j, s) in g.steps.iter().enumerate() {
                write!(
                    html,
                    "<section class=\"step\"><h3><span class=\"eyebrow\">{:02}</span> {}</h3>",
                    j + 1,
                    escape(s.title)
                )
                .unwrap();
                if (i, j) == (1, 0) {
                    html.push_str(r#"<details><summary>Play authentic macOS screen sequence</summary><figure style="margin:1rem 0"><img src="macos-software-update.webp" width="1024" height="768" style="display:block;width:100%;height:auto" alt="Real macOS System Settings showing General and the Software Update check"><figcaption>Captured on macOS Sequoia 15.8.3 (24H241). This animation sequences real screenshots; it is not a continuous recording.</figcaption></figure></details>"#);
                } else if (i, j) == (3, 0) {
                    html.push_str(r#"<details><summary>Play the real Activity Monitor sequence</summary><figure style="margin:1rem 0"><img src="mac-memory-native.webp" width="960" height="640" loading="lazy" style="display:block;width:100%;height:auto" alt="Activity Monitor switches to Memory, with the Memory Pressure graph below the process list"><figcaption>Captured on macOS Sequoia 15.8.3 (24H241). This animation sequences real screenshots; it is not a continuous recording.</figcaption></figure></details>"#);
                } else if let Some((image, description)) = match (i, j) {
                    (1, 2) | (3, 2) => Some((
                        "mac-login.webp",
                        "System Settings → General → Login Items & Extensions",
                    )),
                    (5, 0) => Some(("mac-finder.webp", "System Settings → General → Storage")),
                    _ => None,
                } {
                    write!(html, r#"<details><summary>View the real macOS screen</summary><figure style="margin:1rem 0"><img src="{image}" width="717" height="626" loading="lazy" style="display:block;width:100%;height:auto" alt="{description}"><figcaption>{description}. Screenshot from macOS Sequoia 15.8.3 (24H241); this is a still reference, not a recording.</figcaption></figure></details>"#).unwrap();
                } else if let Some((name, description, w, h)) = match (i, j) {
                    (0, 2) => Some((
                        "quick-scan",
                        "Quick scan button followed by the scan in progress",
                        795,
                        393,
                    )),
                    (4, 2) => Some((
                        "sort-apps",
                        "Installed apps opens its Sort by menu, with Size (Large to small) available",
                        478,
                        583,
                    )),
                    _ => None,
                } {
                    write!(html, r#"<details><summary>Play the real Windows 11 screen sequence</summary><figure style="margin:1rem 0"><img src="win11-{name}.webp" width="{w}" height="{h}" loading="lazy" style="display:block;width:100%;height:auto" alt="{description}"><figcaption>{description}. Captured on Windows 11 Enterprise build 26200. Animated screenshots, not continuous video.</figcaption></figure></details>"#).unwrap();
                } else if let Some((name, description, w, h)) = match (i, j) {
                    (0, 0) | (0, 3) => Some((
                        "security",
                        "Virus & threat protection: Quick scan, Scan options, and Protection history",
                        795,
                        423,
                    )),
                    (2, 0) => Some((
                        "memory",
                        "Task Manager → Processes → Memory column",
                        762,
                        573,
                    )),
                    (2, 2) => Some(("startup", "Settings → Apps → Startup", 478, 583)),
                    (4, 0) => Some(("storage", "Settings → System → Storage", 478, 496)),
                    (4, 2) => Some((
                        "apps",
                        "Settings → Apps → Installed apps; use the Sort by menu",
                        478,
                        583,
                    )),
                    _ => None,
                } {
                    let description = escape(description);
                    write!(html, r#"<details><summary>View the real Windows 11 screen</summary><figure style="margin:1rem 0"><img src="win11-{name}.webp" width="{w}" height="{h}" loading="lazy" style="display:block;width:100%;height:auto" alt="{description}"><figcaption>{description}. Still reference from Windows 11 Enterprise, not a recording.</figcaption></figure></details>"#).unwrap();
                } else {
                    simulation::render(&mut html, g, s, i, j);
                }
                write!(
                    html,
                    "<p>{}</p><p><strong>Why it matters:</strong> {}</p></section>",
                    escape(s.action),
                    escape(s.why)
                )
                .unwrap();
            }
            if group == 4 {
                html.push_str("<p class=\"note\">Game menus can change with a patch. These routes are illustrations, not live captures.</p>");
            }
            write!(
                html,
                "<a href=\"{}\">{} ↗</a></div></details>",
                escape(g.url),
                escape(g.source)
            )
            .unwrap();
        }
        html.push_str("</section>");
    }
    html.push_str("</main></div><footer class=\"footer\"><div class=\"wrap\">fastPass is a guide. It doesn’t scan your device, change settings, or collect telemetry. Not affiliated with the software or game publishers.</div></footer></body></html>\n");
    fs::write("index.html", html)
}
