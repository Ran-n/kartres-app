#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 15:32:38.319872
Revised: 2026/12/24 12:39:51.798629

A stand-in for the account server, for the web walk: accounts, records and settings, kept in memory.

It answers as `kartres-server`'s contract says, only for what the walk does. Nothing in it is safe or lasting.
"""

import http.server
import json
import secrets
import threading
from dataclasses import dataclass
from typing import Any
from urllib.parse import parse_qs, urlsplit

from walker import Server

Reply = tuple[int, dict[str, Any] | None]


def no(status: int, code: str) -> Reply:
    """A refusal."""
    return status, {"error": {"code": code, "message": code}}


@dataclass(frozen=True)
class Request:
    """What a page asked."""

    method: str
    path: str
    after: int
    body: Any
    token: str


class Account:
    """One account and all it holds."""

    def __init__(self, username: str, password: str) -> None:
        """Start with nothing trained."""
        self.username, self.password = username, password
        self.code = self.new_code()
        self.records: list[dict[str, Any]] = []
        self.preferences: dict[str, Any] = {"revision": 0, "document": None}
        self.subscription = {"active": False, "until": None, "renews": False, "source": None}

    def new_code(self) -> str:
        """Make a recovery code, and take it as the account's."""
        self.code = "-".join(secrets.token_hex(2).upper() for _ in range(8))
        return self.code

    def show(self) -> dict[str, Any]:
        """Show the account as the server does."""
        return {"username": self.username, "created_at": "2026-12-23T10:00:00Z", "subscription": self.subscription}

    def keep(self, records: list[dict[str, Any]]) -> Reply:
        """Keep the records that are new."""
        known = {r["id"] for r in self.records}
        fresh = [r for r in records if r["id"] not in known]
        self.records += fresh
        return 200, {"kept": len(fresh)}

    def page(self, after: int) -> Reply:
        """Give up to 500 records, from the one after `after`."""
        page = self.records[after : after + 500]
        end = after + len(page)
        return 200, {"records": page, "next": end, "more": end < len(self.records)}

    def prefer(self, document: Any) -> Reply:
        """Take the settings."""
        self.preferences = {"revision": self.preferences["revision"] + 1, "document": document}
        return 200, {"revision": self.preferences["revision"]}


class Accounts:
    """Every account and every token."""

    def __init__(self) -> None:
        """Start with no account."""
        self.lock = threading.Lock()
        self.accounts: dict[str, Account] = {}
        self.tokens: dict[str, Account] = {}
        self.address = ""

    def enter(self, account: Account) -> dict[str, Any]:
        """Sign a device in."""
        token = secrets.token_urlsafe(32)
        self.tokens[token] = account
        return {"token": token, "account": account.show()}

    def records(self, username: str, _password: str) -> list[dict[str, Any]]:
        """Read an account's log."""
        return self.accounts[username].records

    def make(self, username: str, password: str, records: list[dict[str, Any]]) -> None:
        """Make an account that already holds `records`."""
        self.accounts[username] = Account(username, password)
        self.accounts[username].records = records

    def register(self, body: dict[str, Any]) -> Reply:
        """Make an account."""
        name = body["username"].lower()
        if name in self.accounts:
            return no(409, "username_taken")
        if len(body["password"]) < 10:
            return no(422, "weak_password")
        account = self.accounts[name] = Account(name, body["password"])
        return 201, self.enter(account) | {"recovery_code": account.code}

    def sign_in(self, body: dict[str, Any]) -> Reply:
        """Sign in with the password."""
        account = self.accounts.get(body["username"].lower())
        if not account or account.password != body["password"]:
            return no(401, "wrong_credentials")
        return 201, self.enter(account)

    def recover(self, body: dict[str, Any]) -> Reply:
        """Sign in with the recovery code."""
        account = self.accounts.get(body["username"].lower())
        if not account or account.code != body["recovery_code"]:
            return no(401, "wrong_credentials")
        account.password = body["new_password"]
        return 200, self.enter(account) | {"recovery_code": account.new_code()}

    def open(self, method: str, path: str, body: Any) -> Reply | None:
        """Answer what needs no token; `None` when it does need one."""
        match method, path:
            case "GET", "/v1/subscription/offer":
                return 200, {"available": True, "amount": 299, "currency": "eur", "interval": "month"}
            case "GET", str() if path.startswith("/pay/"):
                self.accounts[path.removeprefix("/pay/")].subscription = {
                    "active": True,
                    "until": "2099-01-15T12:00:00Z",
                    "renews": True,
                    "source": "stripe",
                }
                return 200, {}
            case "POST", "/v1/accounts":
                return self.register(body)
            case "POST", "/v1/sessions":
                return self.sign_in(body)
            case "POST", "/v1/accounts/recover":
                return self.recover(body)
        return None

    def signed(self, request: Request) -> Reply:
        """Answer what an account asks."""
        account = self.tokens.get(request.token)
        if not account:
            return no(401, "invalid_token")
        answers = {
            "GET /v1/account": lambda: (200, account.show()),
            "GET /v1/account/export": lambda: (200, {"account": account.show(), "records": account.records}),
            "DELETE /v1/account": lambda: self.delete(account, request.body),
            "GET /v1/sessions": lambda: self.devices(request.token),
            "DELETE /v1/sessions/current": lambda: self.leave(request.token),
            "POST /v1/subscription/checkout": lambda: (200, {"url": f"{self.address}/pay/{account.username}"}),
            "GET /v1/records": lambda: account.page(request.after),
            "POST /v1/records": lambda: account.keep(request.body["records"]),
            "GET /v1/preferences": lambda: (200, account.preferences),
            "PUT /v1/preferences": lambda: account.prefer(request.body),
        }
        answer = answers.get(f"{request.method} {request.path}")
        return answer() if answer else no(404, "not_found")

    def devices(self, token: str) -> Reply:
        """List the devices signed in to the account of `token`."""
        same = [t for t, account in self.tokens.items() if account is self.tokens[token]]
        return 200, {"sessions": [{"device_name": "Kartres in a browser", "current": t == token} for t in same]}

    def leave(self, token: str) -> Reply:
        """Sign one device out."""
        del self.tokens[token]
        return 204, None

    def delete(self, account: Account, body: dict[str, Any]) -> Reply:
        """Delete an account and sign out its devices."""
        if body["password"] != account.password:
            return no(401, "wrong_credentials")
        self.accounts.pop(account.username)
        self.tokens = {t: a for t, a in self.tokens.items() if a is not account}
        return 204, None


class Handler(http.server.BaseHTTPRequestHandler):
    """Speaks HTTP for the accounts of its server."""

    protocol_version = "HTTP/1.1"
    accounts: Accounts

    def log_message(self, *_args: object) -> None:
        """Say nothing."""

    def answer(self) -> None:
        """Answer one request."""
        size = int(self.headers.get("Content-Length") or 0)
        body = json.loads(self.rfile.read(size)) if size else None
        token = (self.headers.get("Authorization") or "").removeprefix("Bearer ")
        with self.accounts.lock:
            reply = self.accounts.open(self.command, self.path, body)
            status, found = reply or self.accounts.signed(self.asked(body, token))
        self.reply(status, found)

    def asked(self, body: Any, token: str) -> Request:
        """Put the request together."""
        address = urlsplit(self.path)
        after = parse_qs(address.query).get("after", ["0"])[0]
        return Request(self.command, address.path, int(after), body, token)

    def reply(self, status: int, body: dict[str, Any] | None) -> None:
        """Send an answer any page may read."""
        data = b"" if body is None else json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Headers", "Authorization, Content-Type, If-Match")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, PUT, PATCH, DELETE")
        self.send_header("Content-Type", "application/json")
        if status != 204:
            self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_OPTIONS(self) -> None:
        """Let any page ask."""
        self.reply(204, None)

    do_GET = do_POST = do_PUT = do_DELETE = answer


def serve_accounts() -> tuple[http.server.ThreadingHTTPServer, Accounts]:
    """Serve accounts on a free port of this computer."""
    accounts = Accounts()
    handler = type("Handler", (Handler,), {"accounts": accounts})
    server = Server(("127.0.0.1", 0), handler)
    accounts.address = f"http://127.0.0.1:{server.server_port}"
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, accounts
