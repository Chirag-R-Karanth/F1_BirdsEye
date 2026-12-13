# Bird’s Eye

**Desktop v0.4.1** • [Downloads](https://github.com/Chirag-R-Karanth/F1_BirdsEye/releases/tag/v0.4.1) · [Installation and controls](QUICKSTART.md) · [Detailed report](REPORT.md)

Position changes now animate in the timing tower. Press **M** for instant changes, or **E** to inspect the interval. Play through 00:34.5 in Bahrain 2024 to see Norris move ahead of Piastri.

Native Rust, egui and wgpu historical replay. Open the race title at the top, choose a year and pick a Grand Prix. All included races run offline. This is an independent project.
The race menu is bundled with each version. New events require an archive update. Telemetry downloads apply to races already listed.

### Reading the replay
Clock-aligned air and track readings cover 88 events from 2023 onward. Miami 2025 uses a start time recovered from later lap crossings. The 44 earlier races use session averages. Sector splits are included where recorded in 110 races.

* **Car telemetry** is available offline for the 2024 Bahrain GP and the 2025 Japanese GP, plus downloaded or imported races. The green throttle meter shows pedal percentage. The red brake meter shows engagement only. Timestamped weather follows the replay clock where available. DRY indicates no reported rainfall.
* **Lap reconstruction** uses recorded lap times, with movement along a reference circuit interpolated within each lap. Position changes within a lap, the exact start grid, red flag pauses, pit lane travel and collisions are not reproduced. The order and gaps update at crossings. Only drivers with recorded laps appear. OUT means the timing series ended early. Replay stops at the winning time. AVG indicates session averages.
* **Strategy** opens when you click a car or timing row. Click the row again to collapse. The lower strip shows compounds and pit laps. Click anywhere on it to jump to a leader lap. Tyre age counts laps on the stint plus any known starting age. Stint pace compares the three latest completed laps with laps 2–4 of the stint. Traffic, fuel, weather and stops affect this measure. Physical tyre wear is unavailable.
* **Safety cars** are marked in yellow on the timeline. S jumps to the next safety-car lap. Safety-car periods have lap precision, and VSC ~ is an estimate. No physical safety-car coordinates are supplied. D toggles mint highlights where recorded data suggests DRS use. Coverage varies by race. These approximations have no regulatory significance.
* The archive covers 2021–25 and selected 2026 rounds through Brazil. The shortened 2021 Belgian GP uses one classified lap and a 2022 reference outline. 2026 uses previous-season outlines and omits events without a matching track. Missing readings are left unavailable.

## Race engineer

Press **E** or click **Engineer**. The panel can be moved and resized. Press **F** for the 2.5× follow camera.

* **Battles** lists adjacent same-lap drivers within one second. A mint outline marks them. Click a pair or choose a comparison driver. Auto director selects the closest pair. Lap replays use the last timing line. Recorded races use reported gaps rounded to tenths. Ties rounded to zero are excluded. Sector times are for the previous lap, coloured purple for best in the field so far, green for personal best, yellow otherwise.
* **Pit plan** compares one stop with staying out. Change the lap, compound assumptions, pit loss, expected initial pace gain and gain lost per lap. The model subtracts cumulative gain from pit loss, with gain declining linearly. Negative time favours stopping. Rejoin position holds current same-lap gaps fixed. These editable scenarios omit traffic, rival stops, mandatory stops and safety-car effects.
* **Events** jumps to a leader lap for position changes, stops, safety periods or last crossings. A position change can result from a pit stop or retirement.
* **Points** applies standard Grand Prix points to the displayed order and adds them to previous-round driver standings. Provisional only. It excludes the current sprint, fastest-lap bonuses, penalties and shortened-race adjustments.
* **Telemetry** shows available air and track temperatures, weather history, throttle percentage, brake engagement, speed, RPM and DRS. Green, red and blue traces show ten seconds of inputs. No internal tyre, engine or brake temperatures or brake pressure are supplied. DRS is unavailable for the 2026 rules.

### Adding recorded telemetry

For 2023 onward choose a reconstructed race and open **Engineer → Telemetry → Download telemetry**. The optional OpenF1 download runs in the background. Stay on the same race. Allow several minutes and about 200 MB of transfer. Raw responses are staged in `~/.birds-eye` and the app keeps a compact replay for future sessions. If rate-limited, wait and retry to reuse completed responses. Incomplete feeds can prevent import. The offline reconstruction stays playable.

For 2021–22 install Python 3.11+ and FastF1 in a virtual environment. Configure access locally following [FastF1](https://docs.fastf1.dev/) guidance. A valid F1 account or eligible subscription may be required. Credentials stay outside the viewer. On Windows run the following from the extracted folder. On Fedora use `/usr/share/birds-eye/import_fastf1.py` as the script path.

    python -m pip install fastf1
    python import_fastf1.py 2021 22

Select Abu Dhabi 2021 again after import. Replace the year and round to import another event. The converter requires complete position and car samples for the archive drivers. Timing and gaps on these imports update at lap crossings.

### Sources

Lap times, grids and stops come from [Samuel Pombourcq's championship dataset](https://www.kaggle.com/datasets/samuelpombourcq/formula-1-world-championship-1950-2026), circuit samples from [SeanKuo2006](https://huggingface.co/datasets/SeanKuo2006/F1-Telemetry-Data-V2), safety periods from [JTrotman](https://www.kaggle.com/datasets/jtrotman/formula-1-race-events), and conditions and stints from [OpenF1](https://openf1.org/), [QuantumKaze](https://www.kaggle.com/datasets/quantumkaze/f1-weather-dataset-2018-2023), [AeroSpeed Analytics](https://www.kaggle.com/datasets/shivmahlan/aerospeed-analytics) and [Akash Rane](https://www.kaggle.com/datasets/akashrane2609/f1-stint-data-with-aggression-scores). See the linked sources for terms and coverage.

## Launch

**Fedora 42+ (x86-64)** with Vulkan graphics drivers. From the directory containing the RPM run

    sudo dnf install ./birds-eye-0.4.1-1.x86_64.rpm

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

Or pass race.bird as the first argument to the executable. Imports cache API responses under work/<key>. If rate limited, wait and rerun to resume. The importer expects complete timing, stints, intervals, coordinates and car data. Other sessions, especially ones with missing data or retirements, may require adjustments. Standalone files lack the built-in race links used for events and standings.
