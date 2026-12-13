# Bird’s Eye 0.4.0 • Timing tower report

## Scope

This release changes the native Windows and Fedora timing tower. It keeps the existing race archive, replay engine, telemetry importer and browser application. The work relates to [replay issue 3](https://github.com/Chirag-R-Karanth/F1_BirdsEye/issues/3) and [dashboard issue 5](https://github.com/Chirag-R-Karanth/F1_BirdsEye/issues/5).

## What a viewer sees

A driver gaining a position lifts out of the timing tower, slides over the displaced row and settles into the new slot. The displaced driver moves down at the same time. An upward mint triangle indicates a gain and a downward gold triangle indicates a loss. Team stripes, tyre letters and the selected driver outline remain visible. A red background and white **BATTLING** label identify every driver in a qualifying pair. The map retains its mint rings.

For a reproducible example, play the bundled 2024 Bahrain race through 34.5 seconds. The timing samples change from PIA seventh to NOR seventh between 34.25 and 34.50 seconds. At one minute, the timing feed gives 0.9 seconds between VER and LEC and 0.9 seconds between LEC and RUS. LEC belongs to both pairs but receives only one badge.

## How movement works

| Decision | Behaviour |
|---|---|
| Identity | The driver index owns the animation. Selection and click targets move with the driver. |
| Timing | Each move takes 460 milliseconds of display time. Direction indicators last 1.25 seconds. Changing replay speed does not stretch the transition. |
| Path | The row moves between fractional rank slots with cubic smoothstep easing. A sine curve controls horizontal lift and shadow. Advancing rows lift up to 10 pixels, falling rows up to 4 pixels. |
| Draw order | Moving rows draw over stationary ones. A gaining driver draws over a falling driver during a crossing. |
| Rapid changes | A new target starts at the current interpolated slot. There is no backlog of stale swaps. At very high replay speeds some intermediate orders can be skipped. |
| Clock discontinuity | Timeline jumps, restarts and race changes initialise the display directly at the new order. A current animation can finish while paused. |
| Reduced motion | M switches to immediate changes without movement arrows. The setting persists across race selection in the same session. Battle labels remain active. |

The rank numeral immediately reflects the latest order. The animation affects presentation only. It does not alter gaps, race data, driver coordinates or strategy calculations.

## Interpreting battles

The tower uses the same pair list as Race Engineer. Each driver is highlighted when present on either side of at least one pair. Active adjacent cars must share the same lap and have a measured gap greater than zero and no more than one second. The initial frame, OUT entries, lapped gap markers and uncertain zero gaps are excluded. A highlighted row keeps its gap to the leader. Open Battles for the interval between the two cars.

Recorded sessions use differences between reported gaps rounded to tenths. Lap reconstructions use cumulative elapsed times at the previous crossing. Close running is a heuristic. Cars can be within the threshold during safety-car periods, and a timing change may reflect a pit stop or retirement. The label alone does not establish an attempted pass.

## Coverage and validation

The archive contains 132 races, including two full-field offline telemetry examples at Bahrain 2024 and Japan 2025. The other races start from reconstructed timing unless a recording is cached. The app includes timestamped weather for 88 events and averages for 44. Physical tyre wear, brake pressure and internal component temperatures remain unavailable.

All 11 local Rust tests passed with the optional data fixtures and live network check enabled. Nine run without those external dependencies in the desktop build pipeline.

| Check | Evidence |
|---|---|
| Position transitions | Controlled timestamps exercise the halfway crossing, foreground order, reversal before settling, reset and instant mode. |
| Recorded reference | Bahrain samples verify the seventh-place change and both 0.9-second intervals. |
| Red rows and badges | Headless egui rendering counts red backgrounds and BATTLING text against unique participants at 940×660 and 1280×820. Seeking to the initial frame clears both. |
| Replay regression | All archive entries render at start, midpoint and finish. Other tests cover the engineer tabs, recorded channels, time controls and strategy arithmetic. |
| Data integration | A live OpenF1 lap request succeeded. The Japan importer reproduced the bundled replay byte for byte from the local responses. |

## Reproduction and release checks

From the native directory with stable Rust, run `cargo fmt --check` and `cargo test --locked`. Run `cargo test --locked tower` to isolate the new checks. The ignored fixture test requires Japan 2025 raw OpenF1 files under work/10006. The ignored network test requires OpenF1 access.

The release workflow builds the Windows x64 executable and Fedora x86-64 RPM. It publishes the tag packages with SHA-256 hashes after both package jobs succeed. The signatures of the binaries are not certified. Hardware frame pacing, installation on physical desktops and authenticated historical downloads have not been verified here. Check movement at 1× and 16× on the target display and confirm that the selected driver remains clickable during a swap.
