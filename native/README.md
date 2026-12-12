# Bird’s Eye

Native Rust, egui and wgpu historical replay. Open the race title at the top, choose a year and pick a Grand Prix. All included races run offline. This is an independent project.

### Reading the replay

* **Car telemetry** is the 2024 Bahrain GP (OpenF1 session 9472) or a separately imported .bird file. The green throttle meter shows pedal percentage. The red brake meter shows engagement only. The Bahrain temperature and wind measurements follow the clock. DRY indicates no reported rainfall.
* **Lap reconstruction** uses recorded lap times, with movement along a reference circuit interpolated within each lap. Position changes within a lap, the exact start grid, red flag pauses, pit lane travel and collisions are not reproduced. The order and gaps update at crossings. Only drivers with recorded laps appear. OUT means the timing series ended early. Replay stops at the winning time. AVG indicates session averages.
* **Strategy** opens when you click a car or timing row. Click the row again to collapse. The lower strip shows compounds and pit laps. Click anywhere on it to jump to a leader lap. Tyre age counts laps on the stint plus any known starting age. Stint pace compares the three latest completed laps with laps 2–4 of the stint. Traffic, fuel, weather and stops affect this measure. Physical tyre wear is unavailable.
* **Safety cars** are marked in yellow on the timeline. S jumps to the next safety-car lap. Safety-car periods have lap precision, and VSC ~ is an estimate. No physical safety-car coordinates are supplied. D toggles mint highlights where recorded data suggests DRS use. Coverage varies by race. These approximations have no regulatory significance.
* The archive covers 2021–25 and selected 2026 rounds through Brazil. The shortened 2021 Belgian GP uses one classified lap and a 2022 reference outline. 2026 uses previous-season outlines and omits events without a matching track. Missing readings are left unavailable.

### Sources

Lap times, grids and stops come from [Samuel Pombourcq's championship dataset](https://www.kaggle.com/datasets/samuelpombourcq/formula-1-world-championship-1950-2026), circuit samples from [SeanKuo2006](https://huggingface.co/datasets/SeanKuo2006/F1-Telemetry-Data-V2), safety periods from [JTrotman](https://www.kaggle.com/datasets/jtrotman/formula-1-race-events), and conditions and stints from [OpenF1](https://openf1.org/), [QuantumKaze](https://www.kaggle.com/datasets/quantumkaze/f1-weather-dataset-2018-2023) [AeroSpeed Analytics](https://www.kaggle.com/datasets/shivmahlan/aerospeed-analytics) and [Akash Rane](https://www.kaggle.com/datasets/akashrane2609/f1-stint-data-with-aggression-scores). See the linked sources for terms and coverage.

## Launch

**Fedora 42+ (x86-64)** with Vulkan graphics drivers. From the directory containing the RPM run

    sudo dnf install ./birds-eye-0.2.0-1.x86_64.rpm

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
