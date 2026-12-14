# fastPass release roadmap

## Product boundary

Teach users to safely inspect their own devices and make reversible improvements. Start with built-in security and memory tools, human-reviewed cleanup, and one-at-a-time graphics experiments. Never use unattended cleanup, untrusted downloads, registry tweaks, disabled protection, or anti-cheat workarounds. No claim that a clean scan proves a clean computer or that FPS changes generalize across hardware.

## Delivery milestones

| Milestone | Work | Exit gate |
|---|---|---|
| 0.1 · Field guide | Native Rust + egui, searchable guide catalog, session progress, original step previews and publisher references. | Locked Rust tests, static checks, and native screenshots; scope and unverified content labeled. |
| 0.2 · Platform walkthroughs | Compare all OS routes on supported Windows 11 and macOS versions. Create original per-platform, per-screen components for important routes; add reduced-motion mode, keyboard focus checks, and local opt-in progress persistence. | A second tester follows every route on a clean device without supplementary instructions. Include compact window and 125%/150% scaling screenshots. |
| 0.3 · Game validation | Test menu labels in the current Windows builds of Overwatch, League and VALORANT, plus League on supported Macs. Record game build, date, original values, route, trade-offs, and how to revert. | Two repeatable trials per change; document device, resolution, scene, and observed difference. Compare sustained FPS and dips; don't convert a result on one device into a promise. |
| 0.4 · Desktop packages | Build Windows x64 `.exe` and Mac `.app` bundles for supported architectures. Test first-run, graphics fallback, code signing, macOS notarization/stapling, hashes and dependency notices. | Clean Windows and Mac install/launch/uninstall, no admin requirement for routine use, version and file checksums match. Avoid asking users to bypass SmartScreen or Gatekeeper. |
| Later · Optional local insights | Evaluate opt-in, read-only memory and storage inventories with no background monitoring. Clearly distinguish last observed use from inferred "unused". | Explicit consent, no elevation for routine checks, no automatic delete, clear data retention and export controls. |

## Editorial and rights policy

- The MIT license applies to original repository work, not publisher trademarks, footage, fonts, icons, or other media. Mention games and operating systems only to identify the walkthrough target; do not imply endorsement.
- Use original generic menu illustrations with no logos or publisher artwork. Third-party video may be cited with a link; never rip or redistribute it. Keep provenance and written permission for any future external media, including scope and expiry. Verify redistribution terms for dependencies and bundled resources at release.
- Use official docs, specs, and patch notes as primary references. Follow patches with a smoke check of selected routes and note the exact build verified. Change the label to “not checked on this patch” when a menu path drifts.
- Record a screenshot for normal and compact layouts, a longer game title, active playback, empty search, and final-step completion. Check wrapping, alignment, horizontal clipping, keyboard navigation, contrast, and scrolling to the action buttons under scaling.
