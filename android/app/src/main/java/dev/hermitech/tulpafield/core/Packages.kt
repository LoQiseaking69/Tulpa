package dev.hermitech.tulpafield.core

import android.content.Context
import android.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL

/** Result of one `tulpa pkg` command run inside the app. */
data class PkgResult(val ok: Boolean, val output: String, val error: String?)

/**
 * Package development on the phone: `tulpa pkg` (init, key, check, publish, add, install, ...)
 * runs in-process through [TulpaNative.pkg], with the app's files dir as `$HOME`, so the
 * Ed25519 publisher key lives at `files/.tulpa/publisher.key` and never leaves the device.
 */
class Packages(private val context: Context) {
    private val home: File get() = context.filesDir

    /** Blocking; call from a [TulpaThreads] thread (tests run in-process and need the stack). */
    fun pkg(dir: File, vararg args: String): PkgResult {
        val raw = TulpaNative.pkg(arrayOf(*args), dir.absolutePath, home.absolutePath)
        return try {
            val j = JSONObject(raw)
            PkgResult(j.optBoolean("ok"), j.optString("output"), j.optString("error").ifEmpty { null })
        } catch (e: Exception) {
            PkgResult(false, raw, "bad response from runtime")
        }
    }

    fun manifestFile(dir: File) = File(dir, "tulpa.json")
    fun manifest(dir: File): JSONObject? = manifestFile(dir).takeIf { it.exists() }?.let {
        try { JSONObject(it.readText()) } catch (_: Exception) { null }
    }
    fun saveManifest(dir: File, m: JSONObject) = manifestFile(dir).writeText(m.toString(2) + "\n")

    companion object {
        fun bump(v: String, part: Int): String {
            val core = v.substringBefore('-').substringBefore('+').split('.').map { it.toIntOrNull() ?: 0 }
            val (ma, mi, pa) = Triple(core.getOrElse(0) { 0 }, core.getOrElse(1) { 0 }, core.getOrElse(2) { 0 })
            return when (part) { 0 -> "${ma + 1}.0.0"; 1 -> "$ma.${mi + 1}.0"; else -> "$ma.$mi.${pa + 1}" }
        }
    }
}

/** Pushes a project folder to GitHub as one commit, through the REST git-data API (no git binary). */
class GitHubPush(private val token: String, private val log: (String) -> Unit) {
    private val api = "https://api.github.com"

    private class GhError(val code: Int, msg: String) : Exception(msg)

    private fun call(method: String, path: String, body: JSONObject? = null): JSONObject {
        val c = URL(api + path).openConnection() as HttpURLConnection
        c.requestMethod = if (method == "PATCH") "POST" else method
        if (method == "PATCH") c.setRequestProperty("X-HTTP-Method-Override", "PATCH")
        c.setRequestProperty("Authorization", "Bearer $token")
        c.setRequestProperty("Accept", "application/vnd.github+json")
        c.setRequestProperty("X-GitHub-Api-Version", "2022-11-28")
        c.setRequestProperty("User-Agent", "TulpaField")
        c.connectTimeout = 20000; c.readTimeout = 60000
        if (body != null) {
            c.doOutput = true
            c.setRequestProperty("Content-Type", "application/json")
            c.outputStream.use { it.write(body.toString().toByteArray()) }
        }
        val code = c.responseCode
        val text = (if (code in 200..299) c.inputStream else c.errorStream)?.bufferedReader()?.readText().orEmpty()
        if (code !in 200..299) {
            val msg = try { JSONObject(text).optString("message") } catch (_: Exception) { text }
            throw GhError(code, "GitHub $method $path → $code: $msg")
        }
        return if (text.isBlank()) JSONObject() else if (text.trimStart().startsWith("[")) JSONObject().put("items", JSONArray(text)) else JSONObject(text)
    }

    private fun files(root: File): List<File> = root.walkTopDown()
        .onEnter { d -> d == root || !(d.name.startsWith(".") || d.name in setOf("build", "target", "tulpa_modules")) }
        .filter { it.isFile && !it.name.startsWith(".") && it.length() < 50L * 1024 * 1024 }
        .toList()

    /** Returns the new commit's URL. */
    fun push(dir: File, repo: String, branchIn: String, message: String, create: Boolean, private: Boolean, tag: String?): String {
        val (owner, name) = repo.trim().removePrefix("https://github.com/").removeSuffix(".git").split('/').let {
            require(it.size == 2 && it.all(String::isNotBlank)) { "repository must be owner/name" }; it[0] to it[1]
        }
        val info = try { call("GET", "/repos/$owner/$name") } catch (e: GhError) {
            if (e.code != 404 || !create) throw e
            val me = call("GET", "/user").getString("login")
            log("creating $owner/$name …")
            val body = JSONObject().put("name", name).put("private", private).put("description", "Tulpa package")
            if (me.equals(owner, true)) call("POST", "/user/repos", body) else call("POST", "/orgs/$owner/repos", body)
        }
        val branch = branchIn.ifBlank { info.optString("default_branch", "main").ifBlank { "main" } }
        val all = files(dir)
        require(all.isNotEmpty()) { "nothing to push: ${dir.name} is empty" }

        var parent: String? = try {
            call("GET", "/repos/$owner/$name/git/ref/heads/$branch").getJSONObject("object").getString("sha")
        } catch (e: GhError) { if (e.code == 404 || e.code == 409) null else throw e }
        if (parent == null) {
            // empty repository: the git-data API needs one commit first, so seed it through contents
            val seed = all.first()
            val rel = seed.relativeTo(dir).invariantSeparatorsPath
            log("initialising empty repository with $rel")
            try {
                call("PUT", "/repos/$owner/$name/contents/$rel", JSONObject().put("message", message).put("branch", branch)
                    .put("content", Base64.encodeToString(seed.readBytes(), Base64.NO_WRAP)))
            } catch (e: GhError) {
                if (e.code != 422) throw e  // branch missing on a non-empty repo: seed without branch, then branch from default
                call("PUT", "/repos/$owner/$name/contents/$rel", JSONObject().put("message", message)
                    .put("content", Base64.encodeToString(seed.readBytes(), Base64.NO_WRAP)))
            }
            parent = try {
                call("GET", "/repos/$owner/$name/git/ref/heads/$branch").getJSONObject("object").getString("sha")
            } catch (e: GhError) {
                val def = call("GET", "/repos/$owner/$name").optString("default_branch", "main")
                val sha = call("GET", "/repos/$owner/$name/git/ref/heads/$def").getJSONObject("object").getString("sha")
                call("POST", "/repos/$owner/$name/git/refs", JSONObject().put("ref", "refs/heads/$branch").put("sha", sha))
                sha
            }
        }
        val baseTree = call("GET", "/repos/$owner/$name/git/commits/$parent").getJSONObject("tree").getString("sha")
        val tree = JSONArray()
        all.forEachIndexed { i, f ->
            val rel = f.relativeTo(dir).invariantSeparatorsPath
            log("[${i + 1}/${all.size}] $rel")
            val blob = call("POST", "/repos/$owner/$name/git/blobs", JSONObject()
                .put("content", Base64.encodeToString(f.readBytes(), Base64.NO_WRAP)).put("encoding", "base64"))
            tree.put(JSONObject().put("path", rel).put("mode", if (f.canExecute() && f.extension == "sh") "100755" else "100644")
                .put("type", "blob").put("sha", blob.getString("sha")))
        }
        val newTree = call("POST", "/repos/$owner/$name/git/trees", JSONObject().put("base_tree", baseTree).put("tree", tree)).getString("sha")
        val commit = call("POST", "/repos/$owner/$name/git/commits", JSONObject().put("message", message)
            .put("tree", newTree).put("parents", JSONArray().put(parent)))
        val sha = commit.getString("sha")
        call("PATCH", "/repos/$owner/$name/git/refs/heads/$branch", JSONObject().put("sha", sha).put("force", false))
        log("pushed ${all.size} files to $owner/$name@$branch (${sha.take(7)})")
        if (!tag.isNullOrBlank()) {
            try {
                call("POST", "/repos/$owner/$name/git/refs", JSONObject().put("ref", "refs/tags/$tag").put("sha", sha))
                log("tagged $tag")
            } catch (e: GhError) { log(if (e.code == 422) "tag $tag already exists — not moved" else e.message ?: "tag failed") }
        }
        return "https://github.com/$owner/$name/commit/$sha"
    }
}
