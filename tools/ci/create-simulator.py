#!/usr/bin/env python3
import json
import subprocess


def simctl_json(*args):
    return json.loads(subprocess.check_output(["xcrun", "simctl", *args, "-j"]))


def main():
    types = simctl_json("list", "devicetypes")["devicetypes"]
    runtimes = simctl_json("list", "runtimes", "available")["runtimes"]
    iphones = [
        t for t in types
        if t["name"].startswith("iPhone") and "Pro" in t["name"] and "Max" not in t["name"]
    ]
    ios = [r for r in runtimes if r["identifier"].startswith("com.apple.CoreSimulator.SimRuntime.iOS-")]
    if not iphones or not ios:
        raise SystemExit("no iPhone device type or iOS runtime on this runner")
    runtime = sorted(ios, key=lambda r: [int(x) for x in r["version"].split(".")])[-1]["identifier"]
    print(
        subprocess.check_output(
            ["xcrun", "simctl", "create", "nsh-links", iphones[-1]["identifier"], runtime], text=True
        ).strip()
    )


if __name__ == "__main__":
    main()
