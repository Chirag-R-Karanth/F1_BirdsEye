# Native desktop packaging — #3

The native viewer is isolated under native/ and preserves the browser app. Windows x64 uses a portable GUI executable. Fedora x86_64 supports Wayland and X11.

Local validation covered a Linux build, cargo test --locked with headless replay rendering, Windows GNU cross-compilation and PE import inspection, ZIP integrity, and byte comparisons and permissions for all RPM files. The existing replay checks passed on d0bccfd.

These unsigned development packages have optimized application code and debug-profile dependencies. Before a stable release, test installation, graphics, playback and scrubbing on Windows and Fedora, measure frame pacing on hardware and review signing and data redistribution requirements.
