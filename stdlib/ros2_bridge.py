#!/usr/bin/env python3
"""Tulpa <-> ROS 2 bridge (std/ros2). JSON lines on stdin/stdout.

Requests (one JSON object per line on stdin):
  {"op": "subscribe", "topic": "/scan", "type": "sensor_msgs/msg/LaserScan"}
  {"op": "publish",   "topic": "/cmd_vel", "type": "geometry_msgs/msg/Twist", "msg": {...}}
  {"op": "call",      "service": "/reset", "type": "std_srvs/srv/Empty", "request": {}, "id": 3}
  {"op": "shutdown"}
Events (stdout): {"ev": "ready", "distro": ...}, {"ev": "msg", "topic", "msg"},
  {"ev": "reply", "id", "response"}, {"ev": "error", "error"}

Messages are converted with rosidl_runtime_py (message_to_ordereddict / set_message_fields),
so any installed message type works without generated code on the Tulpa side.
"""
import json
import os
import sys
import threading


def emit(obj):
    sys.stdout.write(json.dumps(obj, default=str) + "\n")
    sys.stdout.flush()


def main():
    try:
        import rclpy
        from rclpy.node import Node
        from rosidl_runtime_py.convert import message_to_ordereddict
        from rosidl_runtime_py.set_message import set_message_fields
        from rosidl_runtime_py.utilities import get_message, get_service
    except ImportError as e:
        emit({"ev": "error", "error": f"ROS 2 Python packages not found ({e}); source /opt/ros/<distro>/setup.bash"})
        return 2

    rclpy.init()
    node = Node(os.environ.get("TULPA_ROS2_NODE", "tulpa_bridge"))
    pubs, subs, clients = {}, {}, {}
    lock = threading.Lock()

    def on_msg(topic):
        def cb(m):
            with lock:
                emit({"ev": "msg", "topic": topic, "msg": message_to_ordereddict(m)})
        return cb

    def reader():
        for line in sys.stdin:
            line = line.strip()
            if not line:
                continue
            try:
                r = json.loads(line)
                op = r.get("op")
                if op == "subscribe":
                    t = r["topic"]
                    if t not in subs:
                        subs[t] = node.create_subscription(get_message(r["type"]), t, on_msg(t), int(r.get("depth", 10)))
                elif op == "publish":
                    t = r["topic"]
                    cls = get_message(r["type"])
                    if t not in pubs:
                        pubs[t] = node.create_publisher(cls, t, int(r.get("depth", 10)))
                    m = cls()
                    set_message_fields(m, r.get("msg", {}))
                    pubs[t].publish(m)
                elif op == "call":
                    s = r["service"]
                    cls = get_service(r["type"])
                    if s not in clients:
                        clients[s] = node.create_client(cls, s)
                    req = cls.Request()
                    set_message_fields(req, r.get("request", {}))
                    fut = clients[s].call_async(req)
                    rid = r.get("id")
                    fut.add_done_callback(lambda f, rid=rid: emit({"ev": "reply", "id": rid, "response": message_to_ordereddict(f.result())}))
                elif op == "shutdown":
                    break
                else:
                    emit({"ev": "error", "error": f"unknown op {op!r}"})
            except Exception as e:  # report and keep serving
                with lock:
                    emit({"ev": "error", "error": str(e)})
        rclpy.shutdown()

    threading.Thread(target=reader, daemon=True).start()
    emit({"ev": "ready", "distro": os.environ.get("ROS_DISTRO", "")})
    try:
        rclpy.spin(node)
    except Exception:
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main())
