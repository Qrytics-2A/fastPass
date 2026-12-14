//! Original instructional screen illustrations. No OS or game assets are embedded.
use crate::escape;
use crate::guides::{Guide, Step};
use std::fmt::Write;

pub const CSS: &str = r#"
.sim{margin:.75rem 0 1rem}.sim legend{font-size:.78rem;font-weight:700;color:#0043ce}.sim fieldset{border:0;padding:0;margin:0;min-inline-size:0}.sim input{position:absolute;opacity:0;width:1px;height:1px}.sim label{display:inline-block;cursor:pointer;border:1px solid #8d8d8d;padding:.36rem .64rem;margin:.35rem .25rem .35rem 0;font-size:.85rem;background:#fff}.sim input:checked+label{background:#0043ce;color:#fff;border-color:#0043ce}.sim input:focus-visible+label{outline:3px solid #0f62fe;outline-offset:2px}.screen{position:relative;overflow:hidden;display:grid;grid-template-areas:'screen';isolation:isolate;background:#132343;border:1px solid #344966}.scene{grid-area:screen;display:grid;grid-template-rows:1fr auto;min-height:19rem;visibility:hidden;color:#161616;background:radial-gradient(ellipse at 79% 70%,#5588e6,#172f62 60%,#131d42);font:500 .86rem/1.35 system-ui,sans-serif}.scene.mac{background:linear-gradient(140deg,#2d2768,#985079 62%,#d5886f);grid-template-rows:auto 1fr auto}.menu-bar{background:#292333;color:#fff;padding:.28rem .65rem;font-size:.72rem;letter-spacing:.04em}.window{align-self:center;width:min(91%,35rem);margin:.85rem auto;background:#f4f6fb;border:1px solid #a6b4cc;box-shadow:0 12px 28px #0006;min-width:0}.titlebar{display:flex;justify-content:space-between;gap:.35rem;padding:.45rem .66rem;background:#e5eaf4;border-bottom:1px solid #bec8d7;font-weight:650}.mac .titlebar{background:#ece9ee}.window-grid{display:grid;grid-template-columns:minmax(0,29%) minmax(0,1fr);min-height:9.8rem}.window-nav{min-width:0;padding:.62rem .46rem;background:#e9eef6;color:#313e56;border-right:1px solid #c7d1df;font-size:.72rem;overflow-wrap:anywhere}.window-nav span{display:block;padding:.25rem .1rem}.pane{min-width:0;padding:.6rem}.pane h4{font-size:1rem;margin:0 0 .35rem;overflow-wrap:anywhere}.ui-item{padding:.32rem .45rem;margin:.23rem 0;background:#fff;border:1px solid #d6deeb;overflow-wrap:anywhere}.target{position:relative;margin-right:.6rem;outline:2px solid #0055e8;background:#e3edff;color:#00285e;font-weight:700}.pointer{position:absolute;right:-.65rem;bottom:-.5rem;width:1.28rem;height:1.45rem;filter:drop-shadow(0 1px 1px #0008);animation:click 1.15s ease-out both}.scene.game{background:repeating-linear-gradient(138deg,#283344 0 45px,#222c3b 45px 90px);color:#e7edf8}.game .window{background:#202c3e;border-color:#566982}.game .titlebar,.game .window-nav{background:#101c2b;color:#dbeaff;border-color:#536278}.game .ui-item{background:#2c3d55;border-color:#546782}.game .target{background:#d5e8ff;color:#0b274e}.scene.ow{background-color:#442e30}.ow .titlebar{border-top:3px solid #ff9b43}.league .titlebar{border-top:3px solid #d4b475}.val .titlebar{border-top:3px solid #ff6578}.taskbar{display:flex;align-items:center;justify-content:center;gap:.65rem;padding:.36rem;background:#131b2c;color:#f2f5fc;font-size:.72rem}.taskbar span{padding:.16rem .36rem;background:#33425d}.mac .taskbar{margin:0 auto .36rem;background:#2c233c}.game .taskbar{justify-content:space-between;padding-inline:.7rem}.scene.start .window{max-width:27rem;align-self:end;border-radius:.6rem;background:#f0f4fc}.start .titlebar{background:#f0f4fc}.start .window-grid{grid-template-columns:1fr;min-height:8rem}.start .window-nav{display:none}.search-box{padding:.38rem .55rem;margin-bottom:.45rem;border:1px solid #9cabbe;border-radius:1rem;background:white;color:#3a4660}.scene-caption{margin:.55rem 0 0;color:#525252;font-size:.79rem}.screen .scene{pointer-events:none}.c1:checked~.screen .f1,.c2:checked~.screen .f2,.c3:checked~.screen .f3,.c4:checked~.screen .f4{visibility:visible}.play:checked~.screen .scene{animation:show-frame 1ms steps(1,end) forwards;animation-delay:calc(var(--frame) * 1.8s)}.play:checked~.screen .pointer{animation-delay:calc(var(--frame) * 1.8s)}@keyframes show-frame{from,to{visibility:visible}}@keyframes click{0%{transform:translate(14px,10px)}65%{transform:translate(0,0) scale(1)}76%{transform:scale(.78)}100%{transform:scale(1)}}@media(max-width:460px){.scene{min-height:17rem}.window{width:94%}.window-grid{grid-template-columns:minmax(0,27%) minmax(0,1fr)}.pane,.window-nav{padding:.35rem}.sim label{font-size:.79rem}}@media(prefers-reduced-motion:reduce){.sim .play,.sim .play+label{display:none}.sim .pointer{animation:none!important}}

.scene.win{background:radial-gradient(ellipse at 68% 56%,#3376d7,#102858 58%,#102349)}.scene.mac{background:radial-gradient(ellipse at 80% 20%,#7b64c3,transparent 62%),linear-gradient(150deg,#191639,#50519a 58%,#9e6baf)}.win .window,.mac .window{border-radius:.55rem;overflow:hidden}.win .titlebar,.mac .titlebar{background:#f9f9fb;font-size:.78rem}.mac .titlebar{justify-content:flex-start;gap:.58rem}.traffic{display:inline-flex;gap:.26rem;align-items:center}.traffic i{width:.55rem;height:.55rem;border-radius:50%;background:#ff5f57}.traffic i:nth-child(2){background:#febc2e}.traffic i:nth-child(3){background:#28c840}.win .window-nav,.mac .window-nav{background:#eef0f4}.win .pane,.mac .pane{background:#f9f9fb}.win .taskbar{position:relative;background:#ebeef7;color:#172542;border-top:1px solid #fff}.taskbar .apps{display:flex;gap:.42rem;align-items:center;background:none}.apps i{display:grid;place-content:center;width:1.48rem;height:1.42rem;border-radius:.31rem;background:#2077db;color:#fff;font-style:normal}.apps i:nth-child(2){background:#eee;color:#132343}.apps i:nth-child(3){background:#a36500}.apps i:nth-child(4){background:#526374}.mac .taskbar{border-radius:.72rem;background:#fff4;border:1px solid #fffa;backdrop-filter:blur(8px)}.taskbar .status{background:none;font-variant-numeric:tabular-nums}.game .window{width:96%;border-radius:0}.game .titlebar{font-size:.76rem;letter-spacing:.065em;font-weight:800}.ow .window{background:#eef1f6;color:#172336}.ow .window-nav{background:#dae3ed;color:#172336}.ow .titlebar{background:#eef1f6;color:#172336}.ow .ui-item{background:#e5ecf3;border-color:#b6c4d1}.ow .target{background:#ffe3c7;color:#562700}.league .window{background:#0c1722;border-color:#ac8f58}.league .titlebar,.league .window-nav{color:#e4cb96}.val .window{background:#111e2b}.val .titlebar{border-top-color:#fa5365}.val .target{background:#fbdce1;color:#561425}.scene .desktop-start{background:#0575d9!important;color:white!important}.scene .desktop-start.target{outline-offset:2px}.setup{font-size:.69rem;color:#526273;padding:.35rem}.scene.game .setup{color:#bbc8d9}
"#;

// One concrete endpoint per tutorial step. Example values are deliberately illustrative.
const EXAMPLES: &[&[&str]] = &[
    &[
        "Current threats|Scan options",
        "Protection updates|Security intelligence version",
        "Quick scan|Scan options",
        "Recent actions|Filters",
    ],
    &[
        "Automatic Updates|Updates available vary by device",
        "Suspicious app was blocked|Do not bypass this warning",
        "Open at Login|Allow in the Background",
    ],
    &[
        "Name    CPU    Memory ↓|Example browser    4%    820 MB",
        "File › Save|Close the document window after saving",
        "Startup apps|Example optional app    Off",
    ],
    &[
        "Memory Pressure|Physical Memory    Memory Used",
        "Example editor|Save your document before quitting",
        "Open at Login|Select only an optional item you recognize",
    ],
    &[
        "Local Disk (C:)|Installed apps    Temporary files",
        "☐ Downloads    ☐ Previous Windows installation|Review checked items before removal",
        "Sort by: Size|Example app    3.2 GB    ⋯",
    ],
    &[
        "Applications    Documents|Available space varies by device",
        "Name    Size|Example app    2.4 GB",
        "Locations › External Drive|Open the copied file and check it",
    ],
    &[
        "Display Mode    Resolution|Record original settings",
        "Render Scale    100% → 90% (example)|Change one setting only",
        "Shadow Detail    Medium → Low (example)|Compare the same practice route",
    ],
    &[
        "Graphics    Resolution|Record current values in Practice Tool",
        "Shadows    High → Medium (example)|Leave other options alone",
        "Frame Rate Cap    Example: 120 FPS|Compare frame consistency",
    ],
    &[
        "Client FPS    Text Only (example)|Repeat the same Range drill",
        "Material Quality    High → Medium (example)|Do not change anti-cheat settings",
        "Run the same drill again|Restore your original setting if it did not help",
    ],
];

fn shell(
    g: &Guide,
    gi: usize,
    first: &str,
) -> (&'static str, &'static str, &'static str, &'static str) {
    match gi {
        6 => (
            "game ow",
            "Overwatch",
            "VIDEO|GRAPHICS QUALITY|PERFORMANCE",
            "PRACTICE RANGE",
        ),
        7 => (
            "game league",
            "League of Legends",
            "HOTKEYS|VIDEO|SOUND|INTERFACE",
            "PRACTICE TOOL",
        ),
        8 => (
            "game val",
            "VALORANT",
            "GENERAL|GRAPHICS QUALITY|STATS",
            "THE RANGE",
        ),
        0 if first != "Start" => (
            "win",
            "Windows Security",
            "Home|Virus & threat protection|Account protection|Firewall",
            "Start    Search    Settings",
        ),
        0 => (
            "win",
            "Windows 11",
            "Pinned|All apps|Recommended",
            "Start    Search    Settings",
        ),
        2 if first == "Task Manager" => (
            "win",
            "Task Manager",
            "Processes|Performance|Startup apps",
            "Start    Search    Task Manager",
        ),
        2 if first == "Your open app" => (
            "win",
            "Example editor",
            "File|Edit|View",
            "Start    Search    Example editor",
        ),
        3 if first != "System Settings" => (
            "mac",
            "Activity Monitor",
            "CPU|Memory|Energy|Disk|Network",
            "Finder    Activity Monitor    System Settings",
        ),
        5 if first == "Finder" => (
            "mac",
            "Finder",
            "Favorites|Documents|Locations",
            "Finder    System Settings",
        ),
        1 if first == "Security alert" => (
            "mac",
            "macOS security alert",
            "Security notification",
            "Finder    System Settings",
        ),
        _ if g.os == 2 => (
            "mac",
            "System Settings",
            "General|Appearance|Accessibility|Privacy & Security",
            "Finder    System Settings",
        ),
        _ => (
            "win",
            "Settings",
            "System|Bluetooth & devices|Network & internet|Apps",
            "Start    Search    Settings",
        ),
    }
}

pub fn render(html: &mut String, g: &Guide, s: &Step, gi: usize, si: usize) {
    let (kind, app, nav, dock) = shell(g, gi, s.path[0]);
    let id = format!("sim-{gi}-{si}");
    write!(
        html,
        "<div class=\"sim\"><fieldset><legend>Screen walkthrough</legend>"
    )
    .unwrap();
    for (i, label) in std::iter::once("▶ Play demo")
        .chain(s.path.iter().copied())
        .enumerate()
    {
        let class = if i == 0 {
            "play".to_owned()
        } else {
            format!("c{i}")
        };
        let visible = if i == 0 {
            "▶ Play demo".to_owned()
        } else {
            format!("View {i}")
        };
        let checked = if i == 1 { " checked" } else { "" };
        write!(html, "<input type=\"radio\" class=\"{class}\" id=\"{id}-{i}\" name=\"{id}\"{checked}><label for=\"{id}-{i}\" aria-label=\"{}\">{visible}</label>", escape(label)).unwrap();
    }
    html.push_str("<div class=\"screen\" aria-hidden=\"true\">");
    for (k, &target) in s.path.iter().enumerate() {
        let page = if k == 0 { app } else { s.path[k - 1] };
        let desktop_start = gi == 0 && si == 0 && k == 0;
        let end = k + 1 == s.path.len();
        let mut window = app;
        if gi == 0 && si == 0 {
            window = if k < 2 {
                "Start menu"
            } else {
                "Windows Security"
            };
        }
        if gi == 3 && si == 0 && k == 0 {
            window = "Spotlight Search";
        }
        write!(
            html,
            "<div class=\"scene {kind}{} f{}\" style=\"--frame:{k}\">",
            if gi == 0 && si == 0 && k < 2 {
                " start"
            } else {
                ""
            },
            k + 1
        )
        .unwrap();
        if kind == "mac" {
            write!(html,"<div class=\"menu-bar\"><b>● &nbsp; {}</b> &nbsp; File &nbsp; Edit &nbsp; View &nbsp; Window <span style=\"float:right\">⌕ &nbsp; 9:41</span></div>",escape(window)).unwrap();
        }
        if !desktop_start {
            let controls = if kind == "mac" {
                "<span class=\"traffic\"><i></i><i></i><i></i></span>"
            } else {
                "<span>– &nbsp; □ &nbsp; ×</span>"
            };
            let title = format!("<span>{}</span>", escape(window));
            write!(html,"<div class=\"window\"><div class=\"titlebar\">{}{}</div><div class=\"window-grid\"><div class=\"window-nav\">",if kind=="mac" {controls} else {&title}, if kind=="mac" {&title} else {controls}).unwrap();
            for n in nav.split('|') {
                write!(html, "<span>{}</span>", escape(n)).unwrap();
            }
            html.push_str("</div><div class=\"pane\">");
            if (gi == 0 && si == 0 && k < 2) || (gi == 3 && si == 0 && k == 0) {
                write!(
                    html,
                    "<div class=\"search-box\">{}</div>",
                    if gi == 3 {
                        "Search: Activity Monitor"
                    } else if k == 0 {
                        "Type here to search"
                    } else {
                        "Search: Windows Security"
                    }
                )
                .unwrap();
            }
            write!(html,"<h4>{}</h4><div class=\"ui-item target\">{}<svg class=\"pointer\" viewBox=\"0 0 22 26\"><path d=\"M2 2v18l5-5 4 8 4-2-4-8h8Z\" fill=\"#101827\" stroke=\"white\" stroke-width=\"1.7\" stroke-linejoin=\"round\"/></svg></div>",escape(page),escape(target)).unwrap();
            if end {
                for value in EXAMPLES[gi][si].split('|') {
                    write!(html, "<div class=\"ui-item\">{}</div>", escape(value)).unwrap();
                }
            } else {
                write!(
                    html,
                    "<div class=\"ui-item\">Next: {}</div>",
                    escape(s.path[k + 1])
                )
                .unwrap();
            }
            html.push_str("</div></div></div>");
        } else {
            html.push_str("<div></div>");
        }
        if kind.starts_with("game") {
            write!(html,"<div class=\"taskbar\"><span>{}</span><span class=\"status\">{:02} / {:02}</span></div>",escape(dock),k+1,s.path.len()).unwrap();
        } else {
            let icons = if kind == "mac" {
                "<i>▣</i><i>◈</i><i>⚙</i>"
            } else if desktop_start {
                "<i class=\"desktop-start target\" title=\"Start\"><span style=\"display:none\">Start</span>⊞<svg class=\"pointer\" viewBox=\"0 0 22 26\"><path d=\"M2 2v18l5-5 4 8 4-2-4-8h8Z\" fill=\"#101827\" stroke=\"white\" stroke-width=\"1.7\"/></svg></i><i>⌕</i><i>▰</i><i>⚙</i>"
            } else {
                "<i>⊞</i><i>⌕</i><i>▰</i><i>⚙</i>"
            };
            write!(html,"<div class=\"taskbar\"><span class=\"apps\">{icons}</span><span class=\"status\">9:41 &nbsp; · &nbsp; {:02}/{:02}</span></div>",k+1,s.path.len()).unwrap();
        }
        html.push_str("</div>");
    }
    write!(html,"</div><p class=\"scene-caption\">Simulated view · {} · Select a numbered view to inspect its click target. To replay, select View 1, then Play demo.</p><ol class=\"note\" aria-label=\"Click order\">", escape(app)).unwrap();
    for target in s.path {
        write!(html, "<li>{}</li>", escape(target)).unwrap();
    }
    html.push_str("</ol></fieldset></div>");
}
