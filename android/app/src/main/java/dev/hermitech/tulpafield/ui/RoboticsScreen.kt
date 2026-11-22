@file:OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)

package dev.hermitech.tulpafield.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.hermitech.tulpafield.AppViewModel
import dev.hermitech.tulpafield.core.SimModel
import dev.hermitech.tulpafield.core.TulpaNative
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** Co-simulation protocol requests on the model open in the Sim tab, without going over TCP. */
private object Proto {
    fun call(handle: Long, method: String, params: JSONObject? = null): Result<Any?> {
        if (handle == 0L) return Result.failure(IllegalStateException("no model loaded"))
        val r = JSONObject(TulpaNative.simCall(handle, method, params?.toString()))
        return if (r.has("error")) Result.failure(IllegalStateException(r.optString("error")))
        else Result.success(r.opt("result"))
    }

    fun doubles(handle: Long, field: String): DoubleArray? =
        (call(handle, "get", JSONObject().put("field", field)).getOrNull() as? JSONArray)?.let { a -> DoubleArray(a.length()) { a.optDouble(it) } }

    fun set(handle: Long, field: String, values: DoubleArray): String? =
        call(handle, "set", JSONObject().put("field", field).put("values", JSONArray(values.toList()))).exceptionOrNull()?.message

    /** `[time, steps, clients, playing]` from the renderer's frame call. */
    fun status(handle: Long): FloatArray = TulpaNative.simFrame(handle)?.takeIf { it.size >= 4 } ?: floatArrayOf(0f, 0f, 0f, 0f)
}

private val TABS = listOf("Model", "Control", "Physics", "Record", "Experiments")

@Composable
fun RoboticsScreen(vm: AppViewModel) {
    val st by vm.sim.state.collectAsStateWithLifecycle()
    var tab by rememberSaveable { mutableIntStateOf(0) }
    Scaffold(topBar = {
        TopAppBar(
            title = {
                Column {
                    Text("Robotics")
                    Text(st.model?.name ?: "no model", style = MaterialTheme.typography.labelSmall, color = TF.Dim, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            },
            navigationIcon = { IconButton(onClick = { vm.back() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, "Back") } },
        )
    }) { pad ->
        Column(Modifier.padding(pad).fillMaxSize()) {
            ScrollableTabRow(selectedTabIndex = tab, edgePadding = 8.dp, containerColor = TF.Surface) {
                TABS.forEachIndexed { i, t -> Tab(selected = tab == i, onClick = { tab = i }, text = { Text(t) }) }
            }
            val m = st.model
            if (m == null && tab != 4) {
                EmptyState(Modifier, Icons.Default.ViewInAr, "No model loaded", "Open a MuJoCo model in the Sim tab first.")
                return@Column
            }
            when (tab) {
                0 -> ModelTab(m!!)
                1 -> ControlTab(vm, m!!)
                2 -> PhysicsTab(vm, m!!)
                3 -> RecordTab(vm, m!!)
                else -> ExperimentsTab(vm)
            }
        }
    }
}

// ------------------------------------------------------------------------------------ model

@Composable
private fun ModelTab(m: SimModel) {
    val check = remember(m.path) { runCatching { JSONObject(TulpaNative.modelCheck(m.path)) }.getOrElse { JSONObject().put("problems", JSONArray().put(it.message)) } }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        item {
            Text(File(m.path).name, fontFamily = TF.Mono, fontSize = 12.sp, color = TF.Dim)
            Text("${m.bodies} bodies · ${m.joints} joints · ${m.actuators} actuators · ${m.sensors} sensors · %.2f kg".format(m.mass), fontSize = 13.sp)
            Spacer(Modifier.height(8.dp))
            val problems = check.optJSONArray("problems")
            if (problems == null || problems.length() == 0) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Default.CheckCircle, null, tint = TF.Ok, modifier = Modifier.size(18.dp)); Spacer(Modifier.width(6.dp))
                    Text("Validation: no problems found", color = TF.Ok, fontSize = 13.sp)
                }
            } else {
                for (i in 0 until problems.length()) {
                    Row(verticalAlignment = Alignment.Top, modifier = Modifier.padding(vertical = 2.dp)) {
                        Icon(Icons.Default.Error, null, tint = TF.Err, modifier = Modifier.size(18.dp)); Spacer(Modifier.width(6.dp))
                        Text(problems.optString(i), color = TF.Err, fontSize = 13.sp)
                    }
                }
            }
        }
        for ((key, title) in listOf("joints" to "Joints", "actuators" to "Actuators", "sensors" to "Sensors", "bodies" to "Bodies", "sites" to "Sites")) {
            val arr = check.optJSONArray(key) ?: JSONArray()
            if (arr.length() == 0) continue
            item { Text("$title (${arr.length()})", style = MaterialTheme.typography.labelLarge, color = TF.Violet, modifier = Modifier.padding(top = 12.dp)) }
            items((0 until arr.length()).map { arr.getJSONObject(it) }) { o ->
                Row(Modifier.fillMaxWidth().padding(vertical = 3.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(o.optString("name"), fontFamily = TF.Mono, fontSize = 13.sp, color = TF.Text, modifier = Modifier.weight(0.4f))
                    Text(o.optString("detail"), fontSize = 12.sp, color = TF.Dim, modifier = Modifier.weight(0.5f), maxLines = 2, overflow = TextOverflow.Ellipsis)
                    Text("L${o.optInt("line")}", fontSize = 11.sp, color = TF.Dim, fontFamily = TF.Mono)
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------- control

@Composable
private fun ControlTab(vm: AppViewModel, m: SimModel) {
    val h = vm.sim.handle
    var status by remember { mutableStateOf(Proto.status(h)) }
    LaunchedEffect(h) { while (true) { status = Proto.status(h); delay(250) } }
    val driven = status[2] > 0f
    val acts = m.info.optJSONArray("actuators") ?: JSONArray()
    val joints = m.info.optJSONArray("joints") ?: JSONArray()
    var ctrl by remember(h) { mutableStateOf(Proto.doubles(h, "ctrl") ?: DoubleArray(acts.length())) }
    var qpos by remember(h) { mutableStateOf(Proto.doubles(h, "qpos") ?: DoubleArray(0)) }
    var err by remember { mutableStateOf<String?>(null) }

    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                when { driven -> "A program is driving the model: controls are read-only."; status[3] > 0f -> "Free-running: actuator commands act immediately."; else -> "Paused: joint sliders pose the model; play to see actuators act." },
                fontSize = 12.sp, color = if (driven) TF.Warn else TF.Dim, modifier = Modifier.weight(1f),
            )
            IconButton(onClick = { vm.sim.control(if (status[3] > 0f) "pause" else "play") }, enabled = !driven) {
                Icon(if (status[3] > 0f) Icons.Default.Pause else Icons.Default.PlayArrow, "Play/pause", tint = TF.Cyan)
            }
            IconButton(onClick = {
                vm.sim.control("reset")
                ctrl = Proto.doubles(h, "ctrl") ?: ctrl; qpos = Proto.doubles(h, "qpos") ?: qpos
            }, enabled = !driven) { Icon(Icons.Default.RestartAlt, "Reset") }
        }
        err?.let { Text(it, color = TF.Err, fontSize = 12.sp) }
        if (acts.length() > 0) Text("Actuators", style = MaterialTheme.typography.labelLarge, color = TF.Violet)
        for (i in 0 until acts.length()) {
            val a = acts.getJSONObject(i)
            val r = a.optJSONArray("ctrlrange")
            var lo = r?.optDouble(0) ?: -1.0; var hi = r?.optDouble(1) ?: 1.0
            if (!(hi > lo)) { lo = -1.0; hi = 1.0 }
            val v = ctrl.getOrElse(i) { 0.0 }.coerceIn(lo, hi)
            SliderRow(a.optString("name"), a.optString("joint").takeIf { it.isNotBlank() && it != "null" }?.let { "→ $it" } ?: "", v, lo, hi, !driven) { nv ->
                val next = ctrl.copyOf(acts.length()).also { it[i] = nv }
                err = Proto.set(h, "ctrl", next)
                if (err == null) ctrl = next
            }
        }
        val posable = (0 until joints.length()).map { joints.getJSONObject(it) }.filter { it.optString("type") == "hinge" || it.optString("type") == "slide" }
        if (posable.isNotEmpty()) Text("Joints", style = MaterialTheme.typography.labelLarge, color = TF.Violet, modifier = Modifier.padding(top = 8.dp))
        for (j in posable) {
            val adr = j.optInt("qposadr")
            val hinge = j.optString("type") == "hinge"
            val r = j.optJSONArray("range")
            var lo = r?.optDouble(0) ?: 0.0; var hi = r?.optDouble(1) ?: 0.0
            if (!(hi > lo)) { if (hinge) { lo = -Math.PI; hi = Math.PI } else { lo = -1.0; hi = 1.0 } }
            val v = qpos.getOrElse(adr) { 0.0 }.coerceIn(lo, hi)
            SliderRow(j.optString("name"), if (hinge) "%.1f°".format(Math.toDegrees(v)) else "%.3f m".format(v), v, lo, hi, !driven && status[3] == 0f) { nv ->
                val next = (Proto.doubles(h, "qpos") ?: qpos).copyOf()
                if (adr < next.size) {
                    next[adr] = nv
                    err = Proto.set(h, "qpos", next)
                    if (err == null) qpos = next
                }
            }
        }
    }
}

@Composable
private fun SliderRow(name: String, detail: String, value: Double, lo: Double, hi: Double, enabled: Boolean, onChange: (Double) -> Unit) {
    Column(Modifier.fillMaxWidth()) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(name, fontFamily = TF.Mono, fontSize = 13.sp, modifier = Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(detail, fontSize = 11.sp, color = TF.Dim)
            Spacer(Modifier.width(8.dp))
            Text(fmt(value.toFloat()), fontFamily = TF.Mono, fontSize = 12.sp, color = TF.Cyan)
        }
        Slider(value.toFloat(), { onChange(it.toDouble()) }, valueRange = lo.toFloat()..hi.toFloat(), enabled = enabled)
    }
}

// ---------------------------------------------------------------------------------- physics

private val INTEGRATORS = listOf("Euler", "RK4", "implicit", "implicitfast")

@Composable
private fun PhysicsTab(vm: AppViewModel, m: SimModel) {
    val h = vm.sim.handle
    var opt by remember(h) { mutableStateOf(Proto.call(h, "option").getOrNull() as? JSONObject) }
    var err by remember { mutableStateOf<String?>(null) }
    fun apply(o: JSONObject) {
        err = Proto.call(h, "set_option", o).exceptionOrNull()?.message
        opt = Proto.call(h, "option").getOrNull() as? JSONObject
    }
    val o = opt ?: run { Text("This model's options can't be read: ${err ?: "no protocol 2"}", color = TF.Err, modifier = Modifier.padding(16.dp)); return }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        err?.let { Text(it, color = TF.Err, fontSize = 12.sp) }
        val dt = o.optDouble("timestep")
        Text("Timestep: %.4f s".format(dt))
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf(0.0005, 0.001, 0.002, 0.005, 0.01).forEach { v ->
                FilterChip(kotlin.math.abs(dt - v) < 1e-9, { apply(JSONObject().put("timestep", v)) }, label = { Text("%.4f".format(v).trimEnd('0'), fontSize = 12.sp) })
            }
        }
        val g = o.optJSONArray("gravity")
        val gz = g?.optDouble(2) ?: -9.81
        Text("Gravity (z): %.2f m/s²".format(gz))
        Slider(gz.toFloat(), { v -> apply(JSONObject().put("gravity", JSONArray(listOf(g?.optDouble(0) ?: 0.0, g?.optDouble(1) ?: 0.0, v.toDouble())))) },
            valueRange = -20f..0f)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("Earth" to -9.81, "Moon" to -1.62, "Mars" to -3.71, "Zero-g" to 0.0).forEach { (n, v) ->
                AssistChip(onClick = { apply(JSONObject().put("gravity", JSONArray(listOf(0.0, 0.0, v)))) }, label = { Text(n, fontSize = 12.sp) })
            }
        }
        Text("Integrator")
        val integ = o.optInt("integrator")
        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            INTEGRATORS.forEachIndexed { i, n -> FilterChip(integ == i, { apply(JSONObject().put("integrator", i)) }, label = { Text(n, fontSize = 12.sp) }) }
        }
        val iters = o.optInt("iterations")
        Text("Solver iterations: $iters")
        Slider(iters.toFloat(), { v -> apply(JSONObject().put("iterations", v.toInt())) }, valueRange = 1f..200f)
        Text("Changes apply to the open model immediately and last until it is reloaded. Programs see them through std/mujoco's option().", color = TF.Dim, fontSize = 12.sp)
        Text("Model: ${File(m.path).name}", color = TF.Dim, fontSize = 12.sp, fontFamily = TF.Mono)
    }
}

// ----------------------------------------------------------------------------------- record

private data class Snapshot(val label: String, val state: JSONArray)

@Composable
private fun RecordTab(vm: AppViewModel, m: SimModel) {
    val h = vm.sim.handle
    val scope = rememberCoroutineScope()
    val snaps = remember(h) { mutableStateListOf<Snapshot>() }
    val rows = remember(h) { mutableStateListOf<DoubleArray>() }     // [time, qpos...]
    var recording by remember { mutableStateOf(false) }
    var replaying by remember { mutableStateOf(false) }
    var msg by remember { mutableStateOf<String?>(null) }
    val ed by vm.editor.collectAsStateWithLifecycle()

    LaunchedEffect(recording, h) {
        while (recording) {
            val t = Proto.status(h)[0].toDouble()
            val q = Proto.doubles(h, "qpos")
            if (q != null && (rows.isEmpty() || rows.last()[0] != t)) rows.add(doubleArrayOf(t) + q)
            if (rows.size >= 20000) { recording = false; msg = "Stopped at 20 000 samples" }
            delay(50)
        }
    }

    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        msg?.let { Text(it, color = TF.Cyan, fontSize = 12.sp) }
        Text("Snapshots", style = MaterialTheme.typography.labelLarge, color = TF.Violet)
        Text("Exact MuJoCo states: restoring one continues bit-for-bit.", color = TF.Dim, fontSize = 12.sp)
        OutlinedButton(onClick = {
            val s = Proto.call(h, "state").getOrNull() as? JSONArray
            if (s == null) msg = "Can't read the state" else snaps.add(Snapshot("t = %.3f s".format(Proto.status(h)[0]), s))
        }) { Icon(Icons.Default.PhotoCamera, null); Spacer(Modifier.width(6.dp)); Text("Take snapshot") }
        snaps.forEachIndexed { i, s ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("#${i + 1}  ${s.label}", fontFamily = TF.Mono, fontSize = 13.sp, modifier = Modifier.weight(1f))
                TextButton(onClick = { msg = Proto.call(h, "restore", JSONObject().put("state", s.state)).exceptionOrNull()?.message ?: "Restored #${i + 1}" }) { Text("Restore") }
                IconButton(onClick = { snaps.removeAt(i) }) { Icon(Icons.Default.Delete, "Delete", tint = TF.Dim) }
            }
        }
        HorizontalDivider(Modifier.padding(vertical = 8.dp))
        Text("Trajectory", style = MaterialTheme.typography.labelLarge, color = TF.Violet)
        Text("Samples time and joint positions at 20 Hz while the model runs, by itself or driven by a program.", color = TF.Dim, fontSize = 12.sp)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Button(onClick = { if (!recording) rows.clear(); recording = !recording; msg = null }, enabled = !replaying) {
                Icon(if (recording) Icons.Default.Stop else Icons.Default.FiberManualRecord, null, tint = if (recording) TF.Text else TF.Err)
                Spacer(Modifier.width(6.dp)); Text(if (recording) "Stop" else "Record")
            }
            Text("${rows.size} samples" + (rows.lastOrNull()?.let { " · %.2f s".format(it[0] - rows.first()[0]) } ?: ""), fontSize = 12.sp, color = TF.Dim)
        }
        if (rows.isNotEmpty() && !recording) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = {
                    replaying = true
                    vm.sim.control("pause")
                    scope.launch {
                        for (k in rows.indices) {
                            if (!replaying) break
                            val r = rows[k]
                            Proto.set(h, "qpos", r.copyOfRange(1, r.size))
                            if (k + 1 < rows.size) delay(((rows[k + 1][0] - r[0]) * 1000).toLong().coerceIn(1, 500))
                        }
                        replaying = false
                    }
                }, enabled = !replaying) { Icon(Icons.Default.Replay, null); Spacer(Modifier.width(6.dp)); Text("Replay") }
                if (replaying) TextButton(onClick = { replaying = false }) { Text("Stop replay") }
                OutlinedButton(onClick = {
                    val names = (m.info.optJSONArray("joints") ?: JSONArray()).let { j -> (0 until j.length()).associate { j.getJSONObject(it).optInt("qposadr") to j.getJSONObject(it).optString("name") } }
                    val nq = rows.first().size - 1
                    val header = "time," + (0 until nq).joinToString(",") { i -> names[i]?.let { "$it" } ?: "qpos$i" }
                    val dir = File(ed.project ?: vm.workspace.models.parentFile ?: vm.workspace.models, "recordings").apply { mkdirs() }
                    val f = File(dir, "${m.name}-${SimpleDateFormat("yyyyMMdd-HHmmss", Locale.US).format(Date())}.csv")
                    f.writeText(header + "\n" + rows.joinToString("\n") { r -> r.joinToString(",") { "%.6g".format(Locale.US, it) } } + "\n")
                    msg = "Saved ${f.name}"
                    vm.shareFile(f)
                }) { Icon(Icons.Default.IosShare, null); Spacer(Modifier.width(6.dp)); Text("Export CSV") }
            }
        }
    }
}

// ------------------------------------------------------------------------------ experiments

private class ExpRun(val dir: File, val config: JSONObject?, val summary: JSONObject?, val rows: List<JSONObject>)

private fun readRun(d: File): ExpRun {
    fun obj(n: String) = File(d, n).takeIf { it.exists() }?.let { runCatching { JSONObject(it.readText()) }.getOrNull() }
    val rows = File(d, "metrics.jsonl").takeIf { it.exists() }?.readLines()?.mapNotNull { l -> if (l.isBlank()) null else runCatching { JSONObject(l) }.getOrNull() } ?: emptyList()
    return ExpRun(d, obj("config.json"), obj("summary.json"), rows)
}

@Composable
private fun ExperimentsTab(vm: AppViewModel) {
    val ed by vm.editor.collectAsStateWithLifecycle()
    var refresh by remember { mutableIntStateOf(0) }
    val runs = remember(ed.project, refresh) {
        val roots = listOfNotNull(ed.project, vm.workspace.models.parentFile).distinct()
        roots.flatMap { r -> r.walkTopDown().maxDepth(4).filter { it.isFile && it.name == "metrics.jsonl" }.map { it.parentFile!! }.toList() }
            .distinct().sortedByDescending { it.lastModified() }
    }
    var open by remember { mutableStateOf<File?>(null) }
    val sel = open
    if (sel != null) { RunView(readRun(sel)) { open = null }; return }
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.padding(horizontal = 16.dp, vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            Text("rl.Experiment runs in this project (runs/<name>/)", color = TF.Dim, fontSize = 12.sp, modifier = Modifier.weight(1f))
            IconButton(onClick = { refresh++ }) { Icon(Icons.Default.Refresh, "Refresh") }
        }
        if (runs.isEmpty()) {
            EmptyState(Modifier, Icons.Default.Insights, "No experiments yet", "Train with std/rl and an rl.Experiment: its metrics, checkpoints and config appear here.")
            return@Column
        }
        LazyColumn(contentPadding = PaddingValues(bottom = 24.dp)) {
            items(runs, key = { it.path }) { d ->
                val r = remember(d) { readRun(d) }
                ListItem(
                    leadingContent = { Icon(Icons.Default.Insights, null, tint = TF.Violet) },
                    headlineContent = { Text(d.name, fontFamily = TF.Mono) },
                    supportingContent = {
                        val best = r.rows.mapNotNull { if (it.has("eval_return")) it.optDouble("eval_return") else null }.maxOrNull()
                        Text("${r.rows.size} rows" + (best?.let { " · best eval return %.1f".format(it) } ?: "") +
                            " · " + SimpleDateFormat("MMM d HH:mm", Locale.US).format(Date(d.lastModified())), color = TF.Dim, fontSize = 12.sp)
                    },
                    modifier = Modifier.clickableNoRipple { open = d },
                )
            }
        }
    }
}

@Composable
private fun RunView(r: ExpRun, onClose: () -> Unit) {
    val keys = remember(r) {
        r.rows.flatMap { row -> row.keys().asSequence().filter { k -> k != "step" && row.opt(k) is Number }.toList() }.distinct()
    }
    var metric by remember(r) { mutableStateOf(keys.firstOrNull { it == "eval_return" } ?: keys.firstOrNull { it.contains("return") } ?: keys.firstOrNull()) }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = onClose) { Icon(Icons.AutoMirrored.Filled.ArrowBack, "Runs") }
            Text(r.dir.name, fontFamily = TF.Mono, fontWeight = FontWeight.SemiBold)
        }
        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            keys.forEach { k -> FilterChip(metric == k, { metric = k }, label = { Text(k, fontSize = 12.sp, fontFamily = TF.Mono) }) }
        }
        val m = metric
        if (m != null) {
            val pts = r.rows.mapIndexedNotNull { i, row -> if (row.has(m)) Pair(if (row.has("step")) row.optDouble("step") else i.toDouble(), row.optDouble(m)) else null }
                .filter { !it.first.isNaN() && !it.second.isNaN() }
            MetricChart(pts, TF.Cyan)
            pts.lastOrNull()?.let { Text("$m: last %.4g · min %.4g · max %.4g (%d points)".format(it.second, pts.minOf { p -> p.second }, pts.maxOf { p -> p.second }, pts.size), fontSize = 12.sp, color = TF.Dim) }
        }
        r.summary?.let { s ->
            Text("Summary", style = MaterialTheme.typography.labelLarge, color = TF.Violet)
            s.keys().forEach { k -> Text("$k: ${s.opt(k)}", fontFamily = TF.Mono, fontSize = 12.sp) }
        }
        r.config?.let { c ->
            Text("Config", style = MaterialTheme.typography.labelLarge, color = TF.Violet)
            Text(c.toString(2), fontFamily = TF.Mono, fontSize = 11.sp, color = TF.Dim)
        }
        val ckpts = File(r.dir, "checkpoints").listFiles { f -> f.extension == "json" }?.sortedBy { it.name } ?: emptyList()
        if (ckpts.isNotEmpty()) {
            Text("Checkpoints (${ckpts.size})", style = MaterialTheme.typography.labelLarge, color = TF.Violet)
            Text(ckpts.joinToString("  ") { it.nameWithoutExtension }, fontFamily = TF.Mono, fontSize = 11.sp, color = TF.Dim)
        }
    }
}

@Composable
private fun MetricChart(pts: List<Pair<Double, Double>>, color: Color) {
    Box(Modifier.fillMaxWidth().height(200.dp).background(TF.Surface, RoundedCornerShape(10.dp)).padding(10.dp)) {
        if (pts.size < 2) { Text("Not enough points to plot", color = TF.Dim, fontSize = 12.sp, modifier = Modifier.align(Alignment.Center)); return@Box }
        val x0 = pts.minOf { it.first }; val x1 = pts.maxOf { it.first }
        val y0 = pts.minOf { it.second }; val y1 = pts.maxOf { it.second }
        Canvas(Modifier.fillMaxSize()) {
            val sx = if (x1 > x0) size.width / (x1 - x0) else 0.0
            val sy = if (y1 > y0) size.height / (y1 - y0) else 0.0
            fun at(p: Pair<Double, Double>) = Offset(((p.first - x0) * sx).toFloat(), (size.height - (p.second - y0) * sy).toFloat())
            drawLine(TF.Line, Offset(0f, size.height), Offset(size.width, size.height))
            val path = Path().apply { moveTo(at(pts[0]).x, at(pts[0]).y); for (p in pts.drop(1)) at(p).let { lineTo(it.x, it.y) } }
            drawPath(path, color, style = Stroke(width = 2.dp.toPx()))
        }
        Text(fmt(y1.toFloat()), fontSize = 10.sp, color = TF.Dim, modifier = Modifier.align(Alignment.TopStart))
        Text(fmt(y0.toFloat()), fontSize = 10.sp, color = TF.Dim, modifier = Modifier.align(Alignment.BottomStart))
        Text(fmt(x1.toFloat()), fontSize = 10.sp, color = TF.Dim, modifier = Modifier.align(Alignment.BottomEnd))
    }
}
