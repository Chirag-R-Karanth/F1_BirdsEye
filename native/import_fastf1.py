"""Import a FastF1 race into the native archive cache. Requires fastf1 and numpy."""
from pathlib import Path
import argparse
import json
import struct
import numpy as np

def resample(data, times, field, linear=False):
    samples = data[["SessionTime", field]].dropna().sort_values("SessionTime")
    t = samples.SessionTime.dt.total_seconds().to_numpy()
    v = samples[field].to_numpy(dtype=float)
    if not len(t):
        raise ValueError(f"No {field} samples")
    if linear:
        return np.interp(times,t,v)
    return v[np.maximum(0, np.searchsorted(t,times,"right")-1)]

def write(session, race, dest):
    start = session.session_start_time.total_seconds()
    laps = session.laps.dropna(subset=["LapNumber","Time"])
    last = max(len(c["times"]) for c in race["cars"])
    finish = laps[laps.LapNumber==last].Time.min().total_seconds()
    if not start < finish or finish-start > 49000:
        raise ValueError("Race clock or final lap unavailable")
    t = np.arange(start,finish,0.25)
    frames = []
    best = float("inf")
    track = None
    crossings = laps.groupby("LapNumber").Time.min().dt.total_seconds()
    for c in race["cars"]:
        number = c["name"].split()[0][1:]
        loc = session.pos_data[number]
        car = session.car_data[number]
        ls = laps[laps.DriverNumber==number].sort_values("LapNumber")
        if ls.empty:
            raise ValueError(f"No timing for {number}")
        loc = loc[(loc.X!=0)|(loc.Y!=0)]
        x,y = [resample(loc,t,f,True) for f in ("Y","X")]
        for row in ls.dropna(subset=["LapTime","LapStartTime"]).itertuples():
            duration = row.LapTime.total_seconds()
            if 40 < duration < best:
                a = row.LapStartTime.total_seconds()
                points = np.column_stack((x,y))[(t>=a)&(t<a+duration)]
                if len(points)>duration*3.9:
                    best,track = duration,points.round().astype("<i2")
        clock = ls.Time.dt.total_seconds().to_numpy()
        done = np.searchsorted(clock,t,"right")
        prev = np.maximum(0,done-1)
        lap = np.minimum(ls.LapNumber.to_numpy()[prev]+(done>0),last)
        pos = np.where(done,ls.Position.fillna(99).to_numpy()[prev],c["grid"])
        pos[t>min(car.SessionTime.max().total_seconds(),loc.SessionTime.max().total_seconds())+5]=99
        gap = np.where(done,(clock-crossings.loc[ls.LapNumber].to_numpy())[prev]*10,0)
        compounds = {row.LapNumber:ord(str(row.Compound or "?")[0]) for row in ls.itertuples()}
        cols = [x,y,gap,resample(car,t,"Speed",True),pos,lap,
                [compounds.get(n,63) for n in lap],resample(car,t,"nGear"),
                resample(car,t,"Throttle").clip(0,100),resample(car,t,"Brake"),
                resample(car,t,"DRS"),resample(car,t,"RPM")/100]
        frame = np.zeros(len(t),dtype="<i2,<i2,<i2,<i2,u1,u1,u1,u1,u1,u1,u1,u1")
        for name,values in zip(frame.dtype.names,cols):
            frame[name]=np.rint(values)
        frames.append((c,frame))
    if track is None:
        raise ValueError("No complete reference lap")
    tmp=dest.with_suffix(".tmp")
    with tmp.open("wb") as out:
        title=f"{race['title']} / {race['year']}"
        out.write(struct.pack("<4s48sIIII",b"BE01",title.encode(),len(frames),len(track),len(t),last))
        out.write(track.tobytes())
        for c,f in frames:
            num,name=c["name"].split("  ",1)
            out.write(struct.pack("3s3sB32s",c["code"].encode(),bytes(c["color"]),int(num[1:]),name.encode()))
            out.write(f.tobytes())
    tmp.replace(dest)

if __name__ == "__main__":
    import fastf1
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("year",type=int)
    parser.add_argument("round",type=int)
    args=parser.parse_args()
    with Path(__file__).with_name("archive.jsonl").open() as f:
        race=next((r for r in map(json.loads,f) if r["year"]==args.year and r["round"]==args.round),None)
    if not race or args.year not in (2021,2022):
        parser.error("Choose an archive round from 2021 or 2022")
    dest=Path.home()/".birds-eye"/f"{args.year}-{args.round}.bird"
    dest.parent.mkdir(exist_ok=True)
    if dest.exists():
        parser.error(f"Move the existing {dest} before importing again")
    session=fastf1.get_session(args.year,args.round,"R")
    session.load()
    write(session,race,dest)
    print(f"Saved {dest}. Re-select the race in BirdsEye.")
