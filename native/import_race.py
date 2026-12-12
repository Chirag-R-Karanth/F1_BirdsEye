"""Usage: python import_race.py 9472 "Bahrain GP 2024" bahrain.bird"""
import sys, json, time, struct, pathlib, datetime, urllib.request
import numpy as np

key, title, dest = sys.argv[1:]
assert key.isdecimal()
root = pathlib.Path("work") / key
root.mkdir(exist_ok=True, parents=True)

def get(endpoint, number=""):
    file = root / (endpoint + str(number))
    if not file.exists():
        url = f"https://api.openf1.org/v1/{endpoint}?session_key={key}"
        if number:
            url += f"&driver_number={number}"
        print(url, flush=True)
        time.sleep(1.2)
        with urllib.request.urlopen(url, timeout=120) as r:
            data = json.load(r)
        if not isinstance(data, list) or not data:
            raise ValueError(str(data)[:150])
        file.write_text(json.dumps(data))
    return json.loads(file.read_bytes())

def stamp(s):
    return datetime.datetime.fromisoformat(s).timestamp()

laps = [l for l in get("laps") if l["date_start"]]
start = min(stamp(l["date_start"]) for l in laps)
last = max(l["lap_number"] for l in laps)
end = min(stamp(l["date_start"])+l["lap_duration"] for l in laps if l["lap_number"]==last and l["lap_duration"])
times = np.arange(start,end,0.25)
stints, positions, intervals = map(get, ["stints","position","intervals"])
drivers = get("drivers")
frames = []
track = None
for driver in drivers:
    n = driver["driver_number"]
    def select(data):
        return [r for r in data if r["driver_number"]==n]
    ls = select(laps)
    if not ls: continue
    def series(data, field, convert=float, linear=False, date="date"):
        pairs = sorted((stamp(r[date]),convert(r[field])) for r in data if r[field] is not None)
        t,v = np.array(pairs).T
        if linear: return np.interp(times,t,v)
        return v[np.maximum(0,np.searchsorted(t,times,"right")-1)]
    loc = [r for r in get("location",n) if r["x"] or r["y"]]
    car = get("car_data",n)
    x,y = [series(loc,k,linear=True) for k in ("y","x")]
    if track is None:
        lap = min((l for l in ls if l["lap_duration"]),key=lambda l:l["lap_duration"])
        a = stamp(lap["date_start"])
        track = np.column_stack((x,y))[(times>=a)&(times<a+lap["lap_duration"])].round().astype("<i2")
    lapnum = series(ls,"lap_number",date="date_start")
    tyres = {i:ord(s["compound"][0]) for s in select(stints) for i in range(s["lap_start"],s["lap_end"]+1)}
    gap = series(select(intervals),"gap_to_leader",lambda g:round(float(g)*10) if not isinstance(g,str) else -1)
    pos = series(select(positions),"position")
    pos[times>stamp(loc[-1]["date"])+5]=99
    cols = [x,y,gap,series(car,"speed",linear=True),pos,lapnum,[tyres.get(i,63) for i in lapnum],series(car,"n_gear"),series(car,"throttle"),series(car,"brake"),series(car,"drs"),series(car,"rpm")/100]
    frame = np.zeros(len(times),dtype="i2,i2,i2,i2,u1,u1,u1,u1,u1,u1,u1,u1")
    for k,c in zip(frame.dtype.names,cols): frame[k]=np.rint(c)
    frames.append((driver,frame))
with open(dest,"wb") as out:
    out.write(struct.pack("<4s48sIIII",b"BE01",title.encode()[:48],len(frames),len(track),len(times),last))
    out.write(track.tobytes())
    for d,f in frames:
        out.write(struct.pack("3s3sB32s",d["name_acronym"].encode(),bytes.fromhex(d["team_colour"]),d["driver_number"],d["full_name"].encode()))
        out.write(f.tobytes())
