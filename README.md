# F1 BirdsEye

**Desktop v0.4.0** · [Download for Windows or Fedora](https://github.com/Chirag-R-Karanth/F1_BirdsEye/releases/tag/v0.4.0) · [Quick start](native/QUICKSTART.md) · [Desktop README](native/README.md) · [Release report](native/REPORT.md)

The native viewer includes 132 historical races, an animated timing tower and red BATTLING labels for close pairs.

## Browser viewer

A dependency-free, local-browser Formula 1 **historical race replay** using [OpenF1](https://openf1.org/).

## Run

Requires Python 3.10+ and internet access on first load.

    python birdseye.py

Open http://127.0.0.1:8765 . On Windows, use `py -3 birdseye.py`.

Select season → session → **Load race**. Select any driver in the leaderboard or on the map. Use play/pause, timeline, ±15 seconds and speed controls.

## Features

- Completed sessions from 2023 onward; browser dashboard with approximate bird's-eye circuit path.
- Driver positions, lap progress, timing gaps, selected telemetry, flags, tyre compounds when upstream data exists.
- Historical OpenF1 REST access; no OpenF1 account or pip dependencies.
- Bounded location requests, upstream rate limiter, filesystem cache, explicit failure messages.
- Run tests with `python -m unittest discover -s tests -v`.

## Limitations

**Historical replay only, not live coverage.** OpenF1 requires paid authenticated access for current live sessions. Track positions are approximate GPS data, not real broadcast or precise lane positioning. The initial circuit trace uses the first available telemetry window and may cover only part of the track. Some sessions have missing samples or gaps; the application displays missing values rather than fabricating data. Some timing streams may take time to load under OpenF1 free-tier limits. Caching is by request window, not full offline-session export.

Default interface binds to localhost without authentication; do not publicly expose it. Set `BIRDSEYE_CACHE` to change cache directory. This is an unofficial fan project, not affiliated with Formula 1.
