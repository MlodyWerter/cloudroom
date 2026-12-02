#!/usr/bin/env python3
"""A minimal Codex-shaped stdio harness for tests/sandbox_e2e.py. Unlike tests/core_fixture.py, a turn's text is a
literal shell command, run with the shell this process itself runs under (the container's, when sandboxed): its
combined stdout and stderr becomes the agent's reply. This is a test fixture; it is not a claim of real inference.
"""
import json
import os
import subprocess
import sys
import uuid
from pathlib import Path


def send(message):
    print(json.dumps(message), flush=True)


def event(method, thread, **params):
    send({"method": method, "params": {"threadId": thread, **params}})


def main():
    home = Path(os.environ["CODEX_HOME"]) / "sessions"
    home.mkdir(parents=True, exist_ok=True)
    native = str(uuid.uuid4())
    path = home / (native + ".jsonl")
    path.write_text('{"fixture":"start"}\n')
    for line in sys.stdin:
        message = json.loads(line)
        if "id" not in message:
            continue
        method, params, result = message["method"], message.get("params", {}), {}
        if method == "account/read":
            result = {"account": {"type": "chatgpt", "email": "fixture@example.invalid", "planType": "plus"}, "requiresOpenaiAuth": True}
        elif method == "account/rateLimits/read":
            result = {"rateLimits": {"primary": {"usedPercent": 0}, "secondary": None}}
        elif method == "model/list":
            result = {"data": [{"model": "fixture", "supportedReasoningEfforts": [{"reasoningEffort": "low"}]}], "nextCursor": None}
        elif method == "thread/start":
            path.write_text('{"fixture":"launch"}\n')
            result = {"thread": {"id": native, "path": str(path)}, "model": params["model"]}
        elif method == "thread/resume":
            native = params["threadId"]
            path = home / (native + ".jsonl")
            if not path.exists():
                send({"id": message["id"], "error": {"code": -32600, "message": "no rollout found"}})
                continue
            result = {"thread": {"id": native, "path": str(path)}, "model": params["model"]}
        elif method == "turn/start":
            turn = str(uuid.uuid4())
            send({"id": message["id"], "result": {"turn": {"id": turn}}})
            event("turn/started", native, turn={"id": turn, "status": "inProgress"})
            text = params["input"][0]["text"]
            run = subprocess.run(text, shell=True, capture_output=True, text=True, timeout=30)
            reply = (run.stdout + run.stderr) or "(no output)"
            event("item/completed", native, turnId=turn, item={"id": "text", "type": "agentMessage", "text": reply})
            event("turn/completed", native, turn={"id": turn, "status": "completed"})
            continue
        else:
            continue
        send({"id": message["id"], "result": result})


if __name__ == "__main__":
    main()
