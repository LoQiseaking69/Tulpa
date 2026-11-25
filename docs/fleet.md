# Fleet operations and ROS 2

`std/fleet` is the robot side of fleet operations over Tulpa Link. `std/ros2` bridges Tulpa to
existing ROS 2 systems. Both keep control and telemetry off any chain: a robot never waits on a
blockchain.

## `std/fleet`

```tulpa
import "std/link"
import "std/fleet"

let agent = fleet.Agent(node: link.node("amr-7"), robot: "amr-7",
                        operators: {alice: ["drive", "estop.clear"], bob: []},
                        failsafe_after: 300[ms],
                        on_estop: |why| motors.disable())
agent.on("drive", |args| set_speed(args.v))
every!(20[ms], { agent.tick(); link.spin_all() })
```

```tulpa
let ops = fleet.Console(node: link.node("ops"), id: alice_identity)
ops.command("amr-7", "drive", {v: 0.4})     # {ok: true, result} or {ok: false, reason}
ops.estop("amr-7", "person in aisle")
ops.clear("amr-7")
every!(100[ms], { ops.heartbeat() })
```

[`examples/fleet_ops`](../examples/fleet_ops/main.rav) runs all of this on the simulated
network.

### Commands

A command is a [DePIN envelope](depin.md#envelopes) of kind `command`, signed by an operator
key:

```
{robot, cmd, args, seq, expires}
```

The agent refuses a command when any of these holds:

- the signature is bad, or the signer isn't a configured operator
- the command is for another robot
- `seq` isn't greater than the last one from that operator (replay protection)
- it has expired (wall clock, in ms; `Console.ttl` defaults to 5 s)
- the operator lacks a capability with the command's name, and lacks `*`

Every decision goes to `agent.log`: time, operator, command, outcome and reason.

### Emergency stop and fail-safe

- **Stopping.** `estop` is accepted from **any** configured operator, whatever their
  capabilities. Stopping must never need more permission than seeing the hazard.
- **Latching.** The stop is latched. `on_estop(reason)` runs once per stop. While stopped,
  every command except `estop.clear` is refused.
- **Clearing.** Clearing needs the `estop.clear` capability.
- **Supervision loss.** `agent.tick()` stops the robot if no `/fleet/heartbeat` has arrived
  within `failsafe_after`. The stop stays latched until an operator clears it.
- **Hardware first.** `on_estop` is where the hardware goes safe: drives disabled, brakes on.
  Combine it with `always` envelopes on local signals so the robot also stops on its own
  measurements, with no network involved. See [Proving safety](safety.md).

The agent publishes `{robot, stopped, reason, t}` on `/fleet/<robot>/status` every
`status_period`.

## `std/ros2`

```tulpa
import "std/ros2"
let ros = ros2.Bridge()                                    # runs ros2_bridge.py under rclpy
ros.subscribe("/odom", "nav_msgs/msg/Odometry", |m| print(m.pose.pose.position.x))
ros.publish("/cmd_vel", "geometry_msgs/msg/Twist", {linear: {x: 0.2}})
print(ros.call("/trigger", "std_srvs/srv/Trigger"))
every!(20[ms], { ros.spin() })

ros2.to_link(ros, node, "/scan", "sensor_msgs/msg/LaserScan", "/robot/scan")
ros2.from_link(ros, node, "/robot/cmd_vel", "/cmd_vel", "geometry_msgs/msg/Twist")
```

Tulpa Link stays the native middleware. ROS 2 is an adapter at the edge:

- The bridge is `stdlib/ros2_bridge.py`. It talks to Tulpa as JSON lines over a `proc::`
  process, so the process policy applies.
- It converts messages with `rosidl_runtime_py`, so every installed message and service type
  works with no generated code.
- It needs a sourced ROS 2 environment (Humble, Jazzy or Rolling).
- `command:` replaces the bridge process. The test suite uses a stand-in that speaks the same
  protocol.

| Request | Event |
|---|---|
| `{op: "subscribe", topic, type, depth}` | `{ev: "msg", topic, msg}` |
| `{op: "publish", topic, type, msg}` | |
| `{op: "call", service, type, request, id}` | `{ev: "reply", id, response}` |
| `{op: "shutdown"}` | `{ev: "ready", distro}` at start, `{ev: "error", error}` |

## MuJoCo

Fleet and DePIN programs run against simulated robots in the same process. See
[Robot simulation with MuJoCo](robotics.md) and [Simulation](simulation.md).
