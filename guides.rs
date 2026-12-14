pub struct Step {
    pub title: &'static str,
    pub path: &'static [&'static str],
    pub action: &'static str,
    pub why: &'static str,
}
pub struct Guide {
    pub title: &'static str,
    pub summary: &'static str,
    pub group: usize,
    pub os: usize,
    pub source: &'static str,
    pub url: &'static str,
    pub steps: &'static [Step],
}
macro_rules! step { ($title:literal, [$($path:literal),+], $action:literal, $why:literal) => {Step{title:$title,path:&[$($path),+],action:$action,why:$why}} }
pub const GROUPS: &[&str] = &["All guides", "Security", "Memory", "Storage", "Gaming"];
pub const PLATFORMS: &[&str] = &["All platforms", "Windows 11", "macOS"];
pub const GUIDES: &[Guide] = &[
    Guide {
        title: "Run a malware check",
        summary: "Use Windows Security to scan for threats.",
        group: 1,
        os: 1,
        source: "Microsoft · Windows Security",
        url: "https://support.microsoft.com/windows/stay-protected-with-windows-security-2ae0363d-0ada-c064-8b56-6a39afb6a963",
        steps: &[
            step!(
                "Find Windows Security",
                ["Start", "Windows Security", "Virus & threat protection"],
                "Open Start, search for Windows Security, and select Virus & threat protection. If a work policy or another antivirus manages this page, use the active provider instead.",
                "Running multiple real-time antivirus tools can cause conflicts. Use the protection already configured."
            ),
            step!(
                "Check for updates",
                [
                    "Virus & threat protection",
                    "Protection updates",
                    "Check for updates"
                ],
                "In Virus & threat protection updates, open Protection updates and check for updates.",
                "Current threat definitions help the scanner recognize recently identified malware."
            ),
            step!(
                "Start a quick scan",
                ["Virus & threat protection", "Current threats", "Quick scan"],
                "Select Quick scan and let it finish. For a broader check, choose Scan options and then Full scan. A full scan can take much longer.",
                "A quick scan checks common locations. No scan can guarantee the computer is clean."
            ),
            step!(
                "Read the result",
                [
                    "Windows Security",
                    "Virus & threat protection",
                    "Protection history"
                ],
                "Review detections and follow Windows Security's recommended actions. Don't allow or restore an item just to dismiss the warning. Contact IT on a managed device.",
                "Protection history distinguishes items already handled from detections that need attention."
            ),
        ],
    },
    Guide {
        title: "Check macOS protections",
        summary: "Update macOS and investigate unexpected security warnings.",
        group: 1,
        os: 2,
        source: "Apple · Protecting against malware",
        url: "https://support.apple.com/guide/security/protecting-against-malware-sec469d47bd8/web",
        steps: &[
            step!(
                "Review Software Update",
                ["System Settings", "General", "Software Update"],
                "Save your work and check for Apple updates. Follow your organization's policy on managed Macs.",
                "Apple ships security updates and built-in malware defenses; XProtect is not a user-facing scan button."
            ),
            step!(
                "Take warnings seriously",
                ["Security alert", "Cancel", "Get support"],
                "Don't bypass a malware warning or install a scanner advertised by a pop-up. If you believe an app is legitimate, verify it through its publisher or IT.",
                "A warning is safer to investigate than override. macOS protections do not certify a Mac is clean."
            ),
            step!(
                "Review unfamiliar login items",
                ["System Settings", "General", "Login Items & Extensions"],
                "Review items that start automatically. Verify anything you don't recognize before changing it. If you suspect compromise, use a separate trusted device to contact support.",
                "Login items may be legitimate helpers. An unfamiliar name is not proof of an infection."
            ),
        ],
    },
    Guide {
        title: "Find what's using RAM",
        summary: "Identify heavy apps and reduce unnecessary startup load.",
        group: 2,
        os: 1,
        source: "Microsoft · Improve PC performance",
        url: "https://support.microsoft.com/windows/tips-to-improve-pc-performance-in-windows-b3b3ef5b-5953-fb6a-2528-4bbed82fba96",
        steps: &[
            step!(
                "Look at active apps",
                ["Task Manager", "Processes", "Memory"],
                "Press Ctrl + Shift + Esc. In Processes, select the Memory column to sort. Check during the workload that actually feels slow.",
                "A workload snapshot is more useful than trying to keep RAM usage at an arbitrary percentage."
            ),
            step!(
                "Close only what you recognize",
                ["Your open app", "Save work", "Close normally"],
                "Save your work and close heavy apps or tabs you don't need. Avoid ending unknown processes, parts of Windows, or security tools.",
                "Closing a normal app can free memory without the risk of forcibly ending a system process."
            ),
            step!(
                "Trim startup, then recheck",
                ["Settings", "Apps", "Startup"],
                "Turn off automatic launch for a recognized optional app. Reopen the same workload after your next restart. Switch the app back on if behavior you rely on changes.",
                "A reversible startup change can reduce background load. RAM cleaners often just discard helpful caches."
            ),
        ],
    },
    Guide {
        title: "Read Memory Pressure",
        summary: "Learn whether your Mac is actually short on RAM.",
        group: 2,
        os: 2,
        source: "Apple · View memory usage",
        url: "https://support.apple.com/guide/activity-monitor/view-memory-usage-actmntr1004/mac",
        steps: &[
            step!(
                "Open the Memory tab",
                ["Spotlight", "Activity Monitor", "Memory"],
                "Search for Activity Monitor, select Memory, and reproduce the slow workload. Check the Memory Pressure graph at the bottom.",
                "Memory Pressure is more meaningful than free RAM alone because macOS uses memory for caches."
            ),
            step!(
                "Make one reversible change",
                ["Memory", "High-use app", "Save & quit"],
                "If pressure stays high, save and quit a recognized app or close unused browser tabs. Recheck under the same workload; leave system processes alone.",
                "Comparing the same workload tells you whether the change helped. A momentary spike is not enough to diagnose a problem."
            ),
            step!(
                "Review automatic launch",
                ["System Settings", "General", "Login Items & Extensions"],
                "Remove only recognized optional items from Open at Login. Note what you changed so you can add it back later.",
                "An app that doesn't launch automatically can still be opened whenever you need it."
            ),
        ],
    },
    Guide {
        title: "Reclaim disk space",
        summary: "Review large apps and temporary files before removing anything.",
        group: 3,
        os: 1,
        source: "Microsoft · Free up drive space",
        url: "https://support.microsoft.com/windows/free-up-drive-space-in-windows-85529ccb-c365-490d-b548-831022bc9b32",
        steps: &[
            step!(
                "Identify what's taking space",
                ["Settings", "System", "Storage"],
                "Note available space and open the largest categories. Don't assume a big app is unused. Check your own usage and ask other users of a shared PC.",
                "Storage categories show where space went, not which files are safe to delete."
            ),
            step!(
                "Review cleanup choices",
                ["Storage", "Temporary files", "Review selections"],
                "Read each checkbox. Leave Downloads and anything you want to keep unchecked. Don't remove a previous Windows installation if you still need the rollback option.",
                "Cleanup can be permanent. Some entries are personal files or recovery data."
            ),
            step!(
                "Uninstall optional apps",
                ["Settings", "Apps", "Installed apps"],
                "Review recognized apps by size. Verify local data, saves, and license access before uninstalling. If needed, use external storage for backed-up personal files.",
                "A supported uninstall removes the program more safely than deleting its installation folder."
            ),
        ],
    },
    Guide {
        title: "Make room on your Mac",
        summary: "Review storage categories and remove only what you can replace.",
        group: 3,
        os: 2,
        source: "Apple · Free up storage space",
        url: "https://support.apple.com/en-us/102624",
        steps: &[
            step!(
                "Find the largest categories",
                ["System Settings", "General", "Storage"],
                "Let Storage calculate its categories. Look at Applications and Documents first; don't manually remove macOS system files.",
                "Storage labels help you investigate, but they aren't instructions to delete things."
            ),
            step!(
                "Review unused apps",
                ["Storage", "Applications", "Review larger apps"],
                "Check which large apps you recognize and no longer use. Back up data and check the vendor's uninstall guidance, especially if the app includes an uninstaller.",
                "Uninstalling may remove local preferences or data. Size alone doesn't establish that an app is unused."
            ),
            step!(
                "Move or archive personal files",
                ["Finder", "External storage", "Verify the copy"],
                "Copy large personal files to trusted storage and verify they open. Keep a backup before deleting the originals. Review Trash separately before emptying it.",
                "A verified backup matters more than an extra few gigabytes of free space."
            ),
        ],
    },
    Guide {
        title: "Overwatch · steadier FPS",
        summary: "Test render scale and visual effects in the Practice Range.",
        group: 4,
        os: 1,
        source: "Blizzard · Overwatch patch notes",
        url: "https://overwatch.blizzard.com/en-us/news/patch-notes/",
        steps: &[
            step!(
                "Record a baseline",
                ["Practice Range", "Options", "Video"],
                "Enter the Practice Range. Note your original settings and use the game's performance statistics if available. Repeat the same movement and effects for each comparison.",
                "Practice Range tests are repeatable, but busy team fights can perform differently."
            ),
            step!(
                "Test a lower render scale",
                ["Options", "Video", "Render Scale"],
                "If GPU-limited, lower render scale a small amount, or lower a graphics-quality option if your version places scale elsewhere. Read the UI tooltip before changing a dynamic-scale option.",
                "Rendering fewer pixels can help the GPU, with a possible loss of sharpness. This may do little if you are CPU-limited."
            ),
            step!(
                "Verify in play and revert if needed",
                ["Graphics Quality", "Effects or shadows", "Retest"],
                "Try one lower effects or shadow setting if available. Compare a similar test and then a real match. Restore the original setting if clarity or stability declines.",
                "Changing one option at a time distinguishes a genuine gain from ordinary match-to-match variation."
            ),
        ],
    },
    Guide {
        title: "League of Legends · stable fights",
        summary: "Tune video quality without touching game files.",
        group: 4,
        os: 0,
        source: "Riot · League system requirements",
        url: "https://support.riotgames.com/en-us/league-of-legends/performance/minimum-and-recommended-system-requirements-league-of-legends",
        steps: &[
            step!(
                "Open Practice Tool",
                ["Practice Tool", "Esc", "Video"],
                "Use a practice session rather than a ranked match. Note your current video settings and your FPS before making changes.",
                "Keeping the champion, camera view, and test route the same makes comparisons more useful."
            ),
            step!(
                "Lower shadows or effects",
                ["Video", "Graphics settings", "Shadows or effects"],
                "Reduce one setting by one notch. Repeat a movement and spell sequence. If you're already on minimum, don't edit game files to go lower.",
                "Visual effects can add GPU work in fights. Lower quality can make some scenes less legible."
            ),
            step!(
                "Test an FPS cap",
                ["Video", "Frame rate cap", "Retest"],
                "If FPS swings widely, try a cap your computer can sustain. Compare frame consistency and response; restore your prior cap if play feels worse.",
                "A cap doesn't raise peak FPS. It can trade peak speed for more consistent pacing."
            ),
        ],
    },
    Guide {
        title: "VALORANT · compare graphics settings",
        summary: "Test one change at a time in the Range.",
        group: 4,
        os: 1,
        source: "Riot · VALORANT PC specs",
        url: "https://playvalorant.com/en-us/specs/",
        steps: &[
            step!(
                "Turn on an FPS display",
                ["Settings", "Video", "Stats", "Client FPS"],
                "In the Range, enable Client FPS if the current build offers it. Copy down your existing settings and look for dips while moving and firing.",
                "FPS measures local rendering. Network latency and packet loss are separate problems."
            ),
            step!(
                "Try a lower graphics setting",
                ["Settings", "Video", "Graphics Quality", "Material Quality"],
                "Try reducing Material Quality, or another available graphics setting, by one step. Repeat the same drill and compare. Leave Vanguard and Windows security settings alone.",
                "A small graphics change is reversible and can relieve GPU load without touching anti-cheat or security."
            ),
            step!(
                "Keep only measurable improvements",
                ["Range", "Retest", "Keep or restore"],
                "Compare at least two similar passes. Restore any change that provides no useful gain or hurts visibility. Also check a normal match before treating the result as final.",
                "A training test doesn't replicate every firefight or hardware bottleneck."
            ),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_is_complete() {
        assert_eq!(GUIDES.len(), 9);
        for (i, g) in GUIDES.iter().enumerate() {
            assert!(!GUIDES[..i].iter().any(|other| other.title == g.title));
            assert!((1..GROUPS.len()).contains(&g.group));
            assert!(g.os < PLATFORMS.len());
            assert!(g.url.starts_with("https://"));
            assert!(g.steps.len() >= 3);
            for s in g.steps {
                assert!(!s.action.is_empty() && !s.why.is_empty());
                assert!(s.path.len() >= 2);
            }
        }
    }
}
