#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 16:27:05.151225
Revised: 2026/12/24 12:39:54.671287

Months of training, for the screens that need a past.
"""

import time
from typing import Any

DAY_S = 86_400
SESSIONS, FALLING = 40, 22


class Log:
    """The records of one account; `seed` keeps two accounts' numbers apart."""

    def __init__(self, seed: int) -> None:
        """Start empty."""
        self.seed, self.records = seed, []

    def add(self, at: int, event: dict[str, Any]) -> str:
        """Add a record, and give its number."""
        name = f"{self.seed:08x}-0000-7000-8000-{len(self.records):012x}"
        self.records.append({"id": name, "at": at, "event": event})
        return name

    def train(self, at: int, day: dict[str, Any], how: dict[str, Any], *, rough: bool) -> None:
        """Do every set of `day` to the top of its reps, with the load and the feel of `how`."""
        session = self.add(at, {"kind": "started", "day": day["day"]} | ({"rough": True} if rough else {}))
        for lift in day["lifts"]:
            scheme = lift["scheme"]
            top = scheme["reps"][1]
            done = how | {"reps": top, "target": top} | ({"load_g": 0} if scheme["kit"] == "body" else {})
            event = {"kind": "set", "session": session, "exercise": lift["exercise"]}
            for _ in range(scheme["sets"]):
                self.add(at + 600, event | {"set": done | {"work_s": 40, "rest_s": 90}})
        self.add(at + 3_300, {"kind": "ended", "session": session})


def past(plan: dict[str, Any], seed: int, *, falls: bool = False) -> list[dict[str, Any]]:
    """Train `plan`, a `planned` event, every other day until yesterday. With `falls`, each of the last sessions
    lifts a tenth less than the one before."""
    begun, log, days = int(time.time()) - SESSIONS * 2 * DAY_S, Log(seed), plan["plan"]["days"]
    log.add(begun - 60, plan)
    for i in range(SESSIONS):
        at = begun + i * 2 * DAY_S
        # a first load is found once a set of it is hard
        how = {"load_g": 30_000 + i * 1_500, "feel": "hard" if i < len(days) else "solid"}
        fallen = i - (SESSIONS - FALLING)
        weak = falls and fallen >= 0
        if weak:
            how = {"load_g": int(50_000 * 0.9**fallen), "feel": "limit"}
        log.train(at, days[i % len(days)], how, rough=i == SESSIONS - 1 and not weak)
        if i % 4 == 0:
            log.add(at + 4_000, {"kind": "weighed", "grams": 82_400 - i * 60 + i % 3 * 400})
        if i % 9 == 0:
            log.add(at + 5_000, {"kind": "cardio", "activity": "running", "minutes": 25 + i, "metres": 5_200})
    return log.records
