package dev.hermitech.tulpafield.ui

import android.content.Context
import android.os.Handler
import android.os.Looper
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.OpenInNew
import androidx.compose.material.icons.filled.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.hermitech.tulpafield.AppViewModel
import dev.hermitech.tulpafield.core.GitHubPush
import dev.hermitech.tulpafield.core.Packages
import dev.hermitech.tulpafield.core.TulpaThreads
import org.json.JSONObject
import java.io.File

private val main = Handler(Looper.getMainLooper())

/**
 * Package development: turn the open project into a Tulpa package, edit its manifest, manage
 * dependencies, check and publish it to the registry (signed on-device), and push it to GitHub.
 */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun PackagesScreen(vm: AppViewModel) {
    val ed by vm.editor.collectAsStateWithLifecycle()
    val ctx = LocalContext.current
    val uri = LocalUriHandler.current
    val gh = remember { ctx.getSharedPreferences("github", Context.MODE_PRIVATE) }
    val dir: File? = ed.project
    var tab by remember { mutableIntStateOf(0) }
    var busy by remember { mutableStateOf(false) }
    var log by remember { mutableStateOf("") }
    var rev by remember { mutableIntStateOf(0) }                // bump to re-read tulpa.json
    val manifest = remember(dir, rev) { dir?.let { vm.packages.manifest(it) } }
    var confirmPublish by remember { mutableStateOf(false) }
    var lastCommit by remember { mutableStateOf<String?>(null) }

    fun append(t: String) = main.post { log += t.trimEnd() + "\n" }
    fun pkg(label: String, vararg args: String, after: () -> Unit = {}) {
        val d = dir ?: return
        busy = true; log = "$ tulpa pkg ${args.joinToString(" ")}\n"
        TulpaThreads.start("pkg-$label") {
            val r = vm.packages.pkg(d, *args)
            main.post {
                log += r.output.trimEnd().let { if (it.isEmpty()) "" else it + "\n" }
                log += if (r.ok) "✓ done\n" else "✗ ${r.error}\n"
                busy = false; rev++; vm.refreshProjects(); after()
            }
        }
    }

    Scaffold(topBar = {
        Column {
            TopAppBar(
                title = { Column { Text("Packages"); Text(dir?.name ?: "no project open", style = MaterialTheme.typography.labelSmall, color = TF.Dim) } },
                navigationIcon = { IconButton(onClick = { vm.back() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, "Back") } },
                colors = TopAppBarDefaults.topAppBarColors(containerColor = TF.Surface),
            )
            TabRow(tab) {
                Tab(tab == 0, { tab = 0 }, text = { Text("Develop") })
                Tab(tab == 1, { tab = 1 }, text = { Text("Publish") })
                Tab(tab == 2, { tab = 2 }, text = { Text("GitHub") })
            }
            if (busy) LinearProgressIndicator(Modifier.fillMaxWidth())
        }
    }) { pad ->
        Column(Modifier.padding(pad).fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            if (dir == null) {
                Text("Open a project first (Projects → a project), then come back here to package it.", color = TF.Dim)
                Button(onClick = { vm.go(dev.hermitech.tulpafield.Screen.Projects) }) { Text("Projects") }
                return@Column
            }
            when (tab) {
                0 -> DevelopTab(vm, dir, manifest, busy, { l, a, after -> pkg(l, *a, after = after) }) { rev++ }
                1 -> {
                    if (manifest == null) { Text("This project has no tulpa.json yet. Create one on the Develop tab.", color = TF.Dim); return@Column }
                    Text("${manifest.optString("name")} ${manifest.optString("version")}", fontWeight = FontWeight.SemiBold, fontSize = 18.sp)
                    Text("Publishing checks the manifest, license and README, runs the security scan and every tests/*.rav, signs the release with your Ed25519 publisher key (kept on this device) and uploads it to the Tulpa registry. Versions are permanent: they can be yanked, not replaced.", color = TF.Dim, fontSize = 13.sp)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(enabled = !busy, onClick = { pkg("key", "key") }) { Icon(Icons.Default.Key, null); Spacer(Modifier.width(6.dp)); Text("Publisher key") }
                        OutlinedButton(enabled = !busy, onClick = { pkg("scan", "scan") }) { Icon(Icons.Default.Security, null); Spacer(Modifier.width(6.dp)); Text("Security scan") }
                        OutlinedButton(enabled = !busy, onClick = { pkg("preview", "publish", "--preview") }) { Icon(Icons.Default.Preview, null); Spacer(Modifier.width(6.dp)); Text("Preview listing") }
                        OutlinedButton(enabled = !busy, onClick = { pkg("dry", "publish", "--dry-run") }) { Icon(Icons.Default.Checklist, null); Spacer(Modifier.width(6.dp)); Text("Dry run") }
                    }
                    Button(enabled = !busy, onClick = { confirmPublish = true }, modifier = Modifier.fillMaxWidth()) {
                        Icon(Icons.Default.CloudUpload, null); Spacer(Modifier.width(6.dp)); Text("Publish ${manifest.optString("version")}")
                    }
                    ProfileEditor(busy) { args -> pkg("profile", *args) }
                }
                2 -> GitHubTab(gh, dir, manifest, busy, onStart = { busy = true; log = ""; lastCommit = null }, append = { append(it) },
                    onDone = { url -> main.post { busy = false; lastCommit = url } })
            }
            lastCommit?.let { u -> TextButton(onClick = { uri.openUri(u) }) { Icon(Icons.AutoMirrored.Filled.OpenInNew, null); Spacer(Modifier.width(6.dp)); Text("Open commit on GitHub") } }
            if (log.isNotEmpty()) Card(colors = CardDefaults.cardColors(containerColor = TF.Surface)) {
                SelectionContainer {
                    Text(log, fontFamily = TF.Mono, fontSize = 12.sp, modifier = Modifier.padding(12.dp).horizontalScroll(rememberScrollState()))
                }
            }
        }
    }

    if (confirmPublish && manifest != null) AlertDialog(
        onDismissRequest = { confirmPublish = false },
        title = { Text("Publish ${manifest.optString("name")} ${manifest.optString("version")}?") },
        text = { Text("This signs and uploads the release to the Tulpa registry. Published versions are permanent (they can be yanked, not replaced).") },
        confirmButton = { Button(onClick = { confirmPublish = false; pkg("publish", "publish", "--yes") }) { Text("Publish") } },
        dismissButton = { TextButton(onClick = { confirmPublish = false }) { Text("Cancel") } },
    )
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DevelopTab(vm: AppViewModel, dir: File, manifest: JSONObject?, busy: Boolean, pkg: (String, Array<out String>, () -> Unit) -> Unit, reload: () -> Unit) {
    fun run(label: String, vararg a: String) = pkg(label, a) {}
    if (manifest == null) {
        var name by remember(dir) { mutableStateOf(dir.name.lowercase().replace(Regex("[^a-z0-9-]"), "-").trim('-')) }
        Text("Make this project a Tulpa package", fontWeight = FontWeight.SemiBold, fontSize = 18.sp)
        Text("Creates tulpa.json, a README and main.rav (existing files are kept).", color = TF.Dim, fontSize = 13.sp)
        OutlinedTextField(name, { name = it.lowercase() }, label = { Text("Package name") }, singleLine = true, modifier = Modifier.fillMaxWidth())
        Button(enabled = !busy && name.isNotBlank(), onClick = { run("init", "init", name) }) { Icon(Icons.Default.Inventory2, null); Spacer(Modifier.width(6.dp)); Text("Create package") }
        return
    }
    var version by remember(manifest) { mutableStateOf(manifest.optString("version")) }
    var desc by remember(manifest) { mutableStateOf(manifest.optString("description")) }
    var license by remember(manifest) { mutableStateOf(manifest.optString("license")) }
    var kind by remember(manifest) { mutableStateOf(manifest.optString("kind", "library")) }
    var entry by remember(manifest) { mutableStateOf(manifest.optString("entry", "main.rav")) }
    var repo by remember(manifest) { mutableStateOf(manifest.optString("repository")) }
    var keywords by remember(manifest) { mutableStateOf(manifest.optJSONArray("keywords")?.let { a -> (0 until a.length()).joinToString(", ") { a.optString(it) } } ?: "") }
    var caps by remember(manifest) { mutableStateOf(manifest.optJSONArray("capabilities")?.let { a -> (0 until a.length()).joinToString(", ") { a.optString(it) } } ?: "") }
    var dep by remember { mutableStateOf("") }

    Text("${manifest.optString("name")} — manifest", fontWeight = FontWeight.SemiBold, fontSize = 18.sp)
    Row(verticalAlignment = Alignment.CenterVertically) {
        OutlinedTextField(version, { version = it }, label = { Text("Version") }, singleLine = true, modifier = Modifier.weight(1f))
        Spacer(Modifier.width(8.dp))
        listOf("major" to 0, "minor" to 1, "patch" to 2).forEach { (l, p) -> TextButton(onClick = { version = Packages.bump(version, p) }) { Text(l) } }
    }
    OutlinedTextField(desc, { desc = it }, label = { Text("Description") }, modifier = Modifier.fillMaxWidth())
    Row {
        OutlinedTextField(license, { license = it }, label = { Text("License (SPDX)") }, singleLine = true, modifier = Modifier.weight(1f))
        Spacer(Modifier.width(8.dp))
        OutlinedTextField(kind, { kind = it }, label = { Text("Kind") }, singleLine = true, modifier = Modifier.weight(1f))
    }
    OutlinedTextField(entry, { entry = it }, label = { Text("Entry file") }, singleLine = true, modifier = Modifier.fillMaxWidth())
    OutlinedTextField(repo, { repo = it }, label = { Text("Repository URL") }, singleLine = true, modifier = Modifier.fillMaxWidth(), keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri))
    OutlinedTextField(keywords, { keywords = it }, label = { Text("Keywords (comma separated)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
    OutlinedTextField(caps, { caps = it }, label = { Text("Capabilities (fs, net, process, native, …)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
    Button(enabled = !busy, onClick = {
        fun list(s: String) = org.json.JSONArray(s.split(',').map { it.trim() }.filter { it.isNotEmpty() })
        manifest.put("version", version.trim()).put("description", desc.trim()).put("license", license.trim())
            .put("kind", kind.trim()).put("entry", entry.trim()).put("capabilities", list(caps))
        if (repo.isNotBlank()) manifest.put("repository", repo.trim()) else manifest.remove("repository")
        if (keywords.isNotBlank()) manifest.put("keywords", list(keywords)) else manifest.remove("keywords")
        vm.packages.saveManifest(dir, manifest); vm.toast("tulpa.json saved"); reload()
    }) { Icon(Icons.Default.Save, null); Spacer(Modifier.width(6.dp)); Text("Save manifest") }

    HorizontalDivider()
    Text("Dependencies", fontWeight = FontWeight.SemiBold)
    val deps = manifest.optJSONObject("dependencies")
    if (deps == null || deps.length() == 0) Text("none", color = TF.Dim, fontSize = 13.sp)
    deps?.keys()?.forEach { k ->
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("$k ${deps.optString(k)}", fontFamily = TF.Mono, fontSize = 13.sp, modifier = Modifier.weight(1f))
            IconButton(enabled = !busy, onClick = { run("remove", "remove", k) }) { Icon(Icons.Default.Delete, "Remove") }
        }
    }
    Row(verticalAlignment = Alignment.CenterVertically) {
        OutlinedTextField(dep, { dep = it.trim() }, label = { Text("name or name@^1.2") }, singleLine = true, modifier = Modifier.weight(1f))
        Spacer(Modifier.width(8.dp))
        Button(enabled = !busy && dep.isNotBlank(), onClick = { run("add", "add", dep); dep = "" }) { Text("Add") }
    }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        OutlinedButton(enabled = !busy, onClick = { run("install", "install") }) { Text("Install") }
        OutlinedButton(enabled = !busy, onClick = { run("update", "update") }) { Text("Update") }
        OutlinedButton(enabled = !busy, onClick = { run("tree", "tree") }) { Text("Tree") }
        OutlinedButton(enabled = !busy, onClick = { run("outdated", "outdated") }) { Text("Outdated") }
        OutlinedButton(enabled = !busy, onClick = { run("audit", "audit") }) { Text("Audit") }
    }
}

@Composable
private fun ProfileEditor(busy: Boolean, run: (Array<String>) -> Unit) {
    var open by remember { mutableStateOf(false) }
    var handle by remember { mutableStateOf("") }
    var name by remember { mutableStateOf("") }
    TextButton(onClick = { open = !open }) { Icon(Icons.Default.Person, null); Spacer(Modifier.width(6.dp)); Text(if (open) "Hide author profile" else "Author profile (handle shown on your packages)") }
    if (open) {
        OutlinedTextField(handle, { handle = it.trim() }, label = { Text("Handle, e.g. LoQiseaking69") }, singleLine = true, modifier = Modifier.fillMaxWidth())
        OutlinedTextField(name, { name = it }, label = { Text("Display name (optional)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
        OutlinedButton(enabled = !busy && handle.isNotBlank(), onClick = {
            run(buildList { add("profile"); add("--handle=$handle"); if (name.isNotBlank()) add("--display_name=$name") }.toTypedArray())
        }) { Text("Save profile to registry") }
    }
}

@Composable
private fun GitHubTab(
    gh: android.content.SharedPreferences, dir: File, manifest: JSONObject?, busy: Boolean,
    onStart: () -> Unit, append: (String) -> Unit, onDone: (String?) -> Unit,
) {
    var token by remember { mutableStateOf(gh.getString("token", "") ?: "") }
    var repo by remember(dir) { mutableStateOf(gh.getString("repo:${dir.absolutePath}", null) ?: (gh.getString("owner", "")?.let { if (it.isBlank()) "" else "$it/${dir.name}" } ?: "")) }
    var branch by remember(dir) { mutableStateOf(gh.getString("branch:${dir.absolutePath}", "") ?: "") }
    val ver = manifest?.optString("version").orEmpty()
    var message by remember(dir, ver) { mutableStateOf(if (ver.isNotEmpty()) "${manifest?.optString("name")} $ver" else "Update from Tulpa Field") }
    var create by remember { mutableStateOf(true) }
    var private by remember { mutableStateOf(false) }
    var tag by remember(ver) { mutableStateOf(ver.isNotEmpty()) }

    Text("Push to GitHub", fontWeight = FontWeight.SemiBold, fontSize = 18.sp)
    Text("Commits every file in this project to a GitHub repository in one commit. Needs a token with repo (classic) or Contents: read & write (fine-grained) access; it is stored only on this device.", color = TF.Dim, fontSize = 13.sp)
    OutlinedTextField(token, { token = it.trim() }, label = { Text("GitHub token") }, singleLine = true, visualTransformation = PasswordVisualTransformation(), modifier = Modifier.fillMaxWidth())
    OutlinedTextField(repo, { repo = it.trim() }, label = { Text("Repository (owner/name)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
    OutlinedTextField(branch, { branch = it.trim() }, label = { Text("Branch (blank = default)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
    OutlinedTextField(message, { message = it }, label = { Text("Commit message") }, modifier = Modifier.fillMaxWidth())
    Row(verticalAlignment = Alignment.CenterVertically) { Checkbox(create, { create = it }); Text("Create the repository if missing") }
    if (create) Row(verticalAlignment = Alignment.CenterVertically) { Checkbox(private, { private = it }); Text("…as private") }
    if (ver.isNotEmpty()) Row(verticalAlignment = Alignment.CenterVertically) { Checkbox(tag, { tag = it }); Text("Tag the commit v$ver") }
    Button(enabled = !busy && token.isNotBlank() && repo.contains('/'), modifier = Modifier.fillMaxWidth(), onClick = {
        gh.edit().putString("token", token).putString("owner", repo.substringBefore('/'))
            .putString("repo:${dir.absolutePath}", repo).putString("branch:${dir.absolutePath}", branch).apply()
        onStart()
        TulpaThreads.start("github-push") {
            val url = try {
                GitHubPush(token, append).push(dir, repo, branch, message.ifBlank { "Update" }, create, private, if (tag) "v$ver" else null)
            } catch (e: Exception) { append("✗ ${e.message ?: e.toString()}"); null }
            onDone(url)
        }
    }) { Icon(Icons.Default.CloudUpload, null); Spacer(Modifier.width(6.dp)); Text("Push") }
}
