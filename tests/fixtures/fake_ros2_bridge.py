#!/usr/bin/env python3
"""Stand-in for stdlib/ros2_bridge.py: speaks the same protocol without ROS 2.
Publishing to a topic loops back to subscribers of that topic; calls echo the request."""
import json, sys
subs = set()
def emit(o):
    sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
emit({"ev": "ready", "distro": "fake"})
for line in sys.stdin:
    r = json.loads(line)
    if r["op"] == "subscribe":
        subs.add(r["topic"])
    elif r["op"] == "publish":
        if "bad" in r["type"]:
            emit({"ev": "error", "error": "unknown type " + r["type"]})
        elif r["topic"] in subs:
            emit({"ev": "msg", "topic": r["topic"], "msg": r["msg"]})
    elif r["op"] == "call":
        emit({"ev": "reply", "id": r["id"], "response": {"echo": r["request"]}})
    elif r["op"] == "shutdown":
        break
