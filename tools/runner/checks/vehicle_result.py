"""Grade a finished observer-side vehicle job, without opening the game.

python tools/runner/checks/vehicle_result.py <runner/results/job> --peer driver --require-adoption
Exit 0 = passed, 1 = expectation failed, 2 = insufficient or incompatible evidence.
Use --require-adoption for scenarios that deliberately offer an existing vehicle.
The exit and adoption counters cover the whole job; only occupancy is peer-specific.
"""

import argparse
import json
import re
from pathlib import Path


def check(folder, peer, require_adoption):
    def read(name):
        return (folder / name).read_text(encoding="utf-8-sig")

    result = json.loads(read("result.json"))
    if result["id"] != folder.name or result["reason"] != "time_up" or result.get("world_after_s") is None:
        raise ValueError("job identity, completion, or in-world evidence missing")
    server = read("server.log")
    joins = re.findall(r'^\[[\d. ]+\]\s+join\s+#(\d+)\s+"([^"]+)"', server, re.M)
    ids = [pid for pid, name in joins if name == peer]
    if len(ids) != 1:
        raise ValueError(f"expected exactly one server join for {peer!r}, found {len(ids)}")
    bot = read(f"bot-{peer}.log")
    if not re.search(rf"joined as #{ids[0]}\b", bot) or not re.search(r"\b[1-9]\d* snapshots\b", bot):
        raise ValueError("named bot did not confirm the same join and receive snapshots")
    samples = [line for line in read("revived.log").splitlines() if "] dedicated:" in line]
    required = ["exits", "exits_clean"] + (["cars_adopted"] if require_adoption else [])
    if not samples:
        raise ValueError("no observer telemetry")
    counters = {}
    for key in required:
        m = re.search(rf"\b{key}=(\d+)\b", samples[-1])
        if not m:
            raise ValueError(f"missing final observer counter {key}")
        counters[key] = int(m[1])
    records = re.findall(r"\[car#(\d+):[^\]]*?\binside=(true|false)\b", "\n".join(samples))
    if not records:
        raise ValueError("no per-peer occupancy telemetry")
    occupied = sum(pid == ids[0] and inside == "true" for pid, inside in records)
    yield occupied > 0, f"{peer} (#{ids[0]}) observed inside a vehicle in {occupied} samples"
    exits = counters["exits"]
    clean = counters["exits_clean"]
    yield exits > 0 and clean == exits, f"job-wide clean exits: {clean}/{exits}"
    if require_adoption:
        yield counters["cars_adopted"] > 0, f"job-wide vehicle adoptions: {counters['cars_adopted']}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("result", type=Path)
    parser.add_argument("--peer", required=True, type=str)
    parser.add_argument("--require-adoption", action="store_true")
    args = parser.parse_args()
    if not re.fullmatch(r"[A-Za-z0-9_-]+", args.peer):
        parser.error("use the runner bot's name")
    try:
        checks = list(check(args.result.resolve(), args.peer, args.require_adoption))
    except (OSError, KeyError, TypeError, ValueError) as error:
        print(f"INCONCLUSIVE: {error}")
        return 2
    for passed, detail in checks:
        print(f"{'PASS' if passed else 'FAIL'}: {detail}")
    return int(not all(passed for passed, _ in checks))


if __name__ == "__main__":
    raise SystemExit(main())
