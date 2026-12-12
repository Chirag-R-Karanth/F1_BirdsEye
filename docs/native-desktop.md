# Native desktop packaging — #3

The native viewer is isolated under native/ and preserves the browser app. Windows x64 uses a portable GUI executable. Fedora x86_64 supports Wayland and X11.

Local validation covered a Linux build, cargo test --locked with headless replay rendering, Windows GNU cross-compilation and PE import inspection, ZIP integrity, and byte comparisons and permissions for all RPM files. The existing replay checks passed on d0bccfd.

These unsigned development packages have optimized application code and debug-profile dependencies. Before a stable release, test installation, graphics, playback and scrubbing on Windows and Fedora, measure frame pacing on hardware and review signing and data redistribution requirements.

## Archive and strategy — #4, #5

Version 0.2.0 adds the offline season menu, 132 race selections, DRS highlights, safety-car lap ranges, weather, segmented pedals, pit history, stint pace and interactive lap navigation. See native/README.md for data sources and limitations.

Local validation runs cargo test --locked. It checks the embedded telemetry, every archive entry at three times with expanded profiles, and the 2021 Abu Dhabi winner's elapsed time, safety-car interval and tyre history. Timing reconstructions are approximate, and only 2024 Bahrain includes complete field telemetry in the package. There is no wear sensor data. Release gates remain physical desktop interaction, graphics and frame-pacing checks plus data rights and signing review.

## Race engineer — #3, #4, #5

Version 0.3 adds the Japan 2025 telemetry replay, background OpenF1 import, optional FastF1 conversion, clock-aligned weather where available, sector comparisons, close pairs, driver tracking, pit scenarios, event navigation and projected driver standings. The archive still runs offline.

Tests cover race loading, headless drawing in all five engineer tabs, embedded pedal and DRS changes, close pairs and scenario arithmetic. Integration checks use OpenF1 Japan session 10006, including reconstruction of the bundled binary from raw responses. FastF1 conversion was exercised with a recorded driver sample adapted to its column layout. No authenticated download was tested. Only external source readings are used for telemetry. Strategy and projected points are hypothetical and have the limitations described in native/README.md.

Before a stable release verify interactive performance and installations on physical Windows and Fedora machines, check authenticated imports, and review packaging signatures and redistribution terms.
