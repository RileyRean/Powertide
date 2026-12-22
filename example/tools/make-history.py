"""Writes one week of invented readings, for example screenshots and tests only. Usage: make-history.py <folder>"""
import json, os, random, sys, time

random.seed(4)
out = sys.argv[1]
os.makedirs(out, exist_ok=True)
now = int(time.time())
start = now - 7 * 86400
saving = {"profile": {"value": "power-saver", "because": "On battery"}, "refresh": {"value": "saver", "because": "On battery"},
          "brightness": {"value": "50", "because": "On battery"}, "active": ["On battery", "Otherwise"]}
normal = {"profile": {"value": "power-saver", "because": "Otherwise"}, "refresh": {"value": "normal", "because": "Otherwise"},
          "brightness": None, "active": ["Otherwise"]}
weights = {"firefox": 34, "org.kde.konsole": 5, "org.kde.kate": 9, "org.libreoffice.writer": 12, "desktop": 17, "system": 13}
charge, files = 80.0, {}
for t in range(start, now, 60):
    ago = (now - t) / 3600
    hour = ago % 24
    if 9 < hour < 16.5:  # asleep
        continue
    ac = 2.4 < hour < 6 or 16.5 <= hour < 19
    busy = random.uniform(0.6, 1.5)
    watts = None if ac else round(5.6 + 2.6 * busy, 2)
    charge = min(90, charge + 0.62) if ac else max(8, charge - watts / 60 / 0.55 * 0.6)
    s = {"t": t, "secs": 60, "ac": ac, "pct": int(charge), "watts": watts, "cpu": round((9 if not ac else 16) * busy, 1),
         "bright": 100 if ac else 70, "apps": {k: round(v * busy * random.uniform(0.7, 1.3) / 40, 2) for k, v in weights.items()},
         "would": normal if ac else saving}
    files.setdefault(t // 86400, []).append(json.dumps(s))
for day, lines in files.items():
    with open(os.path.join(out, f"day-{day}.jsonl"), "w") as f:
        f.write("\n".join(lines) + "\n")
