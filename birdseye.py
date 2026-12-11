"""F1 BirdsEye: standard-library HTTP server and OpenF1 historical replay proxy."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import tempfile
import time
from datetime import datetime, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import parse_qs, urlencode, urlsplit
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parent
STATIC = ROOT / "static"
CACHE = Path(os.environ.get("BIRDSEYE_CACHE", str(Path.home() / ".cache" / "f1-birdseye")))
API = "https://api.openf1.org/v1"
ENDPOINTS = {"sessions", "drivers", "laps", "position", "intervals", "location", "car_data", "race_control", "stints", "weather"}
MAX_WINDOW = {"location": 90, "car_data": 90, "position": 3600, "intervals": 3600, "race_control": 3600}
MAX_RESPONSE = 12_000_000
MAX_REQUESTS_PER_MIN = 25
_next_request = 0.0
_requests = []


class UpstreamError(Exception):
    def __init__(self, code: int, message: str):
        self.code = code
        super().__init__(message)


def timestamp(value: str) -> float:
    return datetime.fromisoformat(value.replace("Z", "+00:00")).timestamp()


def iso(value: float) -> str:
    return datetime.fromtimestamp(value, timezone.utc).isoformat(timespec="milliseconds")


def positive_int(value: str, low=1, high=999999) -> int:
    n = int(value)
    if not low <= n <= high:
        raise ValueError("Integer outside accepted range")
    return n


def cached_get(endpoint: str, params: dict[str, str], ttl: int = 86400):
    """Cache only successful JSON payloads and limit upstream bandwidth."""
    global _next_request
    CACHE.mkdir(parents=True, exist_ok=True)
    query = urlencode(sorted(params.items()))
    key = hashlib.sha256(f"{endpoint}?{query}".encode()).hexdigest()
    path = CACHE / f"{key}.json"
    if path.is_file() and time.time() - path.stat().st_mtime < ttl:
        try:
            return json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            pass
    # Strict process-wide pacing with a lock: OpenF1 free tier has a 30/min limit.
    with _rate_lock:
        now = time.monotonic()
        _requests[:] = [t for t in _requests if t > now - 60]
        if len(_requests) >= MAX_REQUESTS_PER_MIN:
            delay = _requests[0] + 60 - now
            if delay > 0:
                time.sleep(delay)
        pause = max(0, _next_request - time.monotonic())
        if pause:
            time.sleep(pause)
        now = time.monotonic()
        _next_request = now + 0.45
        _requests.append(now)
    req = Request(f"{API}/{endpoint}?{query}", headers={"User-Agent": "F1-BirdsEye/3.0", "Accept": "application/json"})
    try:
        with urlopen(req, timeout=25) as response:
            raw = response.read(MAX_RESPONSE + 1)
            if len(raw) > MAX_RESPONSE:
                raise UpstreamError(502, "OpenF1 response exceeds the supported size; choose a shorter time window")
            data = json.loads(raw)
    except HTTPError as exc:
        body = exc.read(300).decode("utf-8", "replace")
        raise UpstreamError(502 if exc.code >= 500 else exc.code, f"OpenF1 HTTP {exc.code}: {body}") from exc
    except (URLError, TimeoutError) as exc:
        raise UpstreamError(502, f"Cannot reach OpenF1: {exc}") from exc
    except json.JSONDecodeError as exc:
        raise UpstreamError(502, "OpenF1 returned invalid JSON") from exc
    if not isinstance(data, list):
        raise UpstreamError(502, "OpenF1 returned an unexpected payload")
    fd, tmp = tempfile.mkstemp(prefix=".birdseye-", dir=CACHE)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as file:
            json.dump(data, file, separators=(",", ":"))
        os.replace(tmp, path)
    finally:
        if os.path.exists(tmp):
            os.unlink(tmp)
    return data


import threading
_rate_lock = threading.Lock()


def api_data(path: str, args: dict[str, list[str]]):
    if path == "/api/health":
        return {"ok": True, "mode": "historical", "upstream": API}
    if path == "/api/sessions":
        year = positive_int(args.get("year", [str(datetime.now(timezone.utc).year)])[0], 2023, 2100)
        sessions = cached_get("sessions", {"year": str(year)}, ttl=3600)
        now = time.time()
        return sorted((s for s in sessions if s.get("date_start") and
                       timestamp(s["date_start"]) < now and s.get("session_key")),
                      key=lambda s: s["date_start"], reverse=True)
    match = re.fullmatch(r"/api/(drivers|laps|position|intervals|location|car_data|race_control|stints|weather)", path)
    if not match:
        raise UpstreamError(404, "Unknown API route")
    endpoint = match.group(1)
    session = positive_int(args.get("session_key", [""])[0])
    params = {"session_key": str(session)}
    if endpoint in MAX_WINDOW:
        if "start" not in args or "end" not in args:
            raise ValueError("start and end Unix timestamps are required for " + endpoint)
        start = float(args["start"][0])
        end = float(args["end"][0])
        if not (0 <= start < end <= time.time() + 120):
            raise ValueError("Invalid timestamp window")
        if end - start > MAX_WINDOW[endpoint]:
            raise ValueError(f"Window exceeds {MAX_WINDOW[endpoint]} seconds")
        params["date>"] = iso(start)
        params["date<"] = iso(end)
    if endpoint in {"location", "car_data"} and args.get("driver_number"):
        params["driver_number"] = str(positive_int(args["driver_number"][0], 1, 99))
    # Race metadata changes more slowly than replay windows; cache for 1 week.
    return cached_get(endpoint, params, ttl=604800)


class Handler(BaseHTTPRequestHandler):
    def respond(self, data, status=200, content_type="application/json"):
        payload = json.dumps(data, separators=(",", ":")).encode() if content_type == "application/json" else data
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(payload)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.end_headers()
        self.wfile.write(payload)

    def do_GET(self):
        url = urlsplit(self.path)
        try:
            if url.path.startswith("/api/"):
                self.respond(api_data(url.path, parse_qs(url.query)))
                return
            asset = {"/": ("index.html", "text/html; charset=utf-8"),
                     "/app.js": ("app.js", "text/javascript; charset=utf-8"),
                     "/telemetry-worker.js": ("telemetry-worker.js", "text/javascript; charset=utf-8"),
                     "/styles.css": ("styles.css", "text/css; charset=utf-8")}.get(url.path)
            if not asset:
                raise UpstreamError(404, "Resource not found")
            self.respond((STATIC / asset[0]).read_bytes(), content_type=asset[1])
        except (ValueError, OverflowError, KeyError) as exc:
            self.respond({"error": str(exc) or "Invalid request"}, 400)
        except UpstreamError as exc:
            self.respond({"error": str(exc)}, exc.code)
        except (BrokenPipeError, ConnectionResetError):
            pass

    def log_message(self, fmt, *args):
        print(f"{self.address_string()} - {fmt % args}")


def main():
    parser = argparse.ArgumentParser(description="Local OpenF1 historical race dashboard")
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=8765)
    args = parser.parse_args()
    if not 1 <= args.port <= 65535:
        parser.error("port must be between 1 and 65535")
    address = (args.host, args.port)
    print(f"F1 BirdsEye → http://{args.host}:{args.port}/")
    print("Historical sessions only. This server does not expose paid live data.")
    with ThreadingHTTPServer(address, Handler) as httpd:
        httpd.serve_forever()


if __name__ == "__main__":
    main()
