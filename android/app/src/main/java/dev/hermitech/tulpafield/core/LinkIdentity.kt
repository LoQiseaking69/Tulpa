package dev.hermitech.tulpafield.core

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.system.Os
import java.io.File
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * The phone's Tulpa Link identity: a 32-byte X25519 private key, kept on disk only wrapped
 * (AES-256-GCM) by a non-exportable Android Keystore key. At start-up it is unwrapped and handed
 * to the runtime ([TulpaNative.linkSetIdentity]), so secure `std/link` nodes on the phone use it
 * instead of a plaintext key file. The trust and revocation lists live in `files/link`
 * (`TULPA_LINK_HOME`).
 */
object LinkIdentity {
    private const val ALIAS = "tulpa_link_identity_wrap"
    private const val FORMAT: Byte = 1
    private const val IV = 12
    private const val TAG = 16
    private val AAD = "tulpa-link-identity-v1".toByteArray()

    /** Public key (hex) of the installed identity, or "" when none could be installed. */
    @Volatile var publicKey: String = ""; private set
    @Volatile var error: String? = null; private set

    fun dir(ctx: Context) = File(ctx.filesDir, "link")
    private fun file(ctx: Context) = File(dir(ctx), "identity.wrapped")

    fun install(ctx: Context) {
        val d = dir(ctx).apply { mkdirs() }
        Os.setenv("TULPA_LINK_HOME", d.absolutePath, true)
        try {
            val key = loadOrCreate(ctx)
            try { publicKey = TulpaNative.linkSetIdentity(key) } finally { key.fill(0) }
            if (publicKey.isEmpty()) throw IllegalStateException("the runtime rejected the identity")
            error = null
        } catch (t: Throwable) {
            publicKey = ""
            error = t.message ?: t.toString()
        }
    }

    /** Replaces the identity with a new one. Peers that pinned the old key must trust the new one. */
    fun rotate(ctx: Context) {
        file(ctx).delete()
        install(ctx)
    }

    private fun wrapKey(): SecretKey {
        val ks = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (ks.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        val g = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        g.init(
            KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build()
        )
        return g.generateKey()
    }

    private fun loadOrCreate(ctx: Context): ByteArray {
        val f = file(ctx)
        val k = wrapKey()
        if (f.exists()) {
            val b = f.readBytes()
            if (b.size != 1 + IV + 32 + TAG || b[0] != FORMAT) {
                throw IllegalStateException("${f.name} is corrupt; rotate the identity in Settings")
            }
            val c = Cipher.getInstance("AES/GCM/NoPadding")
            c.init(Cipher.DECRYPT_MODE, k, GCMParameterSpec(TAG * 8, b, 1, IV))
            c.updateAAD(AAD)
            return c.doFinal(b, 1 + IV, b.size - 1 - IV)
        }
        val priv = ByteArray(32).also { SecureRandom().nextBytes(it) }
        val c = Cipher.getInstance("AES/GCM/NoPadding")
        c.init(Cipher.ENCRYPT_MODE, k) // the Keystore chooses a fresh IV
        c.updateAAD(AAD)
        val ct = c.doFinal(priv)
        val iv = c.iv
        if (iv.size != IV) throw IllegalStateException("unexpected IV length ${iv.size}")
        val tmp = File(f.parentFile, f.name + ".tmp")
        tmp.writeBytes(byteArrayOf(FORMAT) + iv + ct)
        if (!tmp.renameTo(f)) {
            tmp.delete()
            throw IllegalStateException("cannot write ${f.path}")
        }
        return priv
    }
}
