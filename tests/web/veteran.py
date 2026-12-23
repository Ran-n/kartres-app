#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 16:27:05.151225
Revised: 2026/12/23 18:24:26.890905

Months of training, for the screens that need a past.
"""

import time
from typing import Any

DAY_S = 86_400
SESSIONS = 40


def past(plan: dict[str, Any], seed: int) -> list[dict[str, Any]]:
    """Train `plan`, a `planned` event, every other day until yesterday; `seed` keeps two accounts' numbers apart."""
    begun = int(time.time()) - SESSIONS * 2 * DAY_S
    records: list[dict[str, Any]] = []

    def add(at: int, event: dict[str, Any]) -> str:
        records.append({"id": f"{seed:08x}-0000-7000-8000-{len(records):012x}", "at": at, "event": event})
        return records[-1]["id"]

    add(begun - 60, plan)
    days = plan["plan"]["days"]
    for i in range(SESSIONS):
        # a first load is found once a set of it is hard
        feel = "hard" if i < len(days) else "solid"
        at, day = begun + i * 2 * DAY_S, days[i % len(days)]
        session = add(at, {"kind": "started", "day": day["day"], **({"rough": True} if i == SESSIONS - 1 else {})})
        for lift in day["lifts"]:
            scheme = lift["scheme"]
            body = scheme["kit"] == "body"
            for _ in range(scheme["sets"]):
                done = {
                    "load_g": 0 if body else 30_000 + i * 1_500,
                    "reps": scheme["reps"][1],
                    "target": scheme["reps"][1],
                    "feel": feel,
                }
                add(
                    at + 600,
                    {
                        "kind": "set",
                        "session": session,
                        "exercise": lift["exercise"],
                        "set": done | {"work_s": 40, "rest_s": 90},
                    },
                )
        add(at + 3_300, {"kind": "ended", "session": session})
        if i % 4 == 0:
            add(at + 4_000, {"kind": "weighed", "grams": 82_400 - i * 60 + i % 3 * 400})
        if i % 9 == 0:
            add(at + 5_000, {"kind": "cardio", "activity": "running", "minutes": 25 + i, "metres": 5_200})
    return records
