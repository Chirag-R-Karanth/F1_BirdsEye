# Bird’s Eye

Native Rust, egui and wgpu race replay. Includes the 2024 Bahrain Grand Prix, from race start to the winner's finish, using historical [OpenF1](https://openf1.org/) data, session 9472. Unofficial. Position estimates are interpolated from recorded samples and may differ from the racing line. Track outline comes from a fast lap. Timing updates can arrive asynchronously. Labels hide when crowded.

## Launch

**Fedora 42+ (x86-64)** with Vulkan graphics drivers. From the directory containing the RPM run

    sudo dnf install ./birds-eye-0.1.0-1.x86_64.rpm

Launch F1 BirdsEye from the desktop menu or run `birds-eye`. Supports Wayland and X11. Remove with `sudo dnf remove birds-eye`.

**Windows 10/11 (x64)** with current graphics drivers. Extract the ZIP and double-click `birds-eye.exe`. The app is portable. Both packages are unsigned.

## Build from source

Install stable Rust and the system C++ build tools. In the native folder run

    cargo run --locked --release

No Python or network is needed for playback once built. Run cargo test --locked to exercise replay loading, seeking, classification and headless UI drawing.

## Controls

Select a timing row for the driver's telemetry. Drag or click the timeline to seek. Space toggles playback, left and right skip 10 seconds, up and down change speed from 0.1x to 256x, R returns to the start and L toggles other driver labels. Gaps are in seconds to the leader. Tyres use S, M, H, I and W.

## Import another session

Use Python 3.11+ and NumPy. Find an OpenF1 race session key at https://api.openf1.org/v1/sessions?year=2024&session_name=Race and replace the example key and title.

    python -m pip install numpy
    python import_race.py 9472 "Bahrain GP 2024" race.bird
    cargo run --release --locked -- race.bird

Or pass race.bird as the first argument to the executable. Imports cache API responses under work/<key>. If rate limited, wait and rerun to resume. The importer expects complete timing, stints, intervals, coordinates and car data. Other sessions, especially ones with missing data or retirements, may require adjustments. No dedicated safety car or pit event overlay in this version.
