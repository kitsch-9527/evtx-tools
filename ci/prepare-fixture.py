"""Prepare the pinned System event log used by parser and shard tests."""
from hashlib import sha256
from pathlib import Path
from urllib.request import urlopen

NAME = "DE_WinEventLogSvc_Crash_System_7036.evtx"
URL = (
    "https://raw.githubusercontent.com/sbousseaden/EVTX-ATTACK-SAMPLES/"
    "4ceed2f4706daf601c212a8f91c113dd85349a2c/Defense%20Evasion/" + NAME
)
DIGEST = "026f7df81fd1ac2b8c98678d340b05ffc330f8e944026ec75af48df00b1ce871"
path = Path(__file__).resolve().parents[1] / "data/test-dataset/evtx" / NAME
if path.exists():
    data = path.read_bytes()
else:
    with urlopen(URL, timeout=60) as response:
        data = response.read()
if sha256(data).hexdigest() != DIGEST:
    raise SystemExit(f"Unexpected SHA-256 for {NAME}")
if not path.exists():
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
