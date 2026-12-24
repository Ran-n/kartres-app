#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 16:55:12.077653
Revised: 2026/12/24 12:39:53.302174

A running `kartres-server`, for the web walk: what the walk needs besides the app itself.
"""

import json
import shlex
import subprocess
import urllib.request
from typing import Any

PAGE = 500


class RealAccounts:
    """The accounts of a running server; `grant` is the command that gives an account a subscription."""

    def __init__(self, address: str, grant: str) -> None:
        """Keep where the server is and how its owner grants a subscription."""
        self.address, self.grant = address.rstrip("/"), shlex.split(grant)

    def ask(self, method: str, path: str, *, body: Any = None, token: str = "") -> dict[str, Any]:
        """Ask the server, and fail on a refusal."""
        data = None if body is None else json.dumps(body).encode()
        headers = {"Content-Type": "application/json"} | ({"Authorization": f"Bearer {token}"} if token else {})
        request = urllib.request.Request(self.address + path, data, headers, method=method)
        with urllib.request.urlopen(request, timeout=10) as answer:
            return json.loads(answer.read() or b"{}")

    def records(self, username: str, password: str) -> list[dict[str, Any]]:
        """Read the start of an account's log."""
        body = {"username": username, "password": password, "device_name": "walk"}
        token = self.ask("POST", "/v1/sessions", body=body)["token"]
        return self.ask("GET", f"/v1/records?after=0&limit={PAGE}", token=token)["records"]

    def make(self, username: str, password: str, records: list[dict[str, Any]]) -> None:
        """Make an account that already holds `records`."""
        body = {"username": username, "password": password, "device_name": "walk"}
        token = self.ask("POST", "/v1/accounts", body=body)["token"]
        for start in range(0, len(records), PAGE):
            self.ask("POST", "/v1/records", body={"records": records[start : start + PAGE]}, token=token)

    def subscribe(self, username: str) -> None:
        """Give the account a subscription, as its owner can."""
        subprocess.run([*self.grant, username, "30"], check=True, capture_output=True)
