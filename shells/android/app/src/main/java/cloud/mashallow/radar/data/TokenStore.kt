package cloud.mashallow.radar.data

import android.content.Context
import android.content.SharedPreferences
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey

/**
 * Bearer token + server URL storage. The token lives in
 * EncryptedSharedPreferences whose master key is held by the
 * Android Keystore; it is never logged or written to plain prefs.
 * Server URL is not secret but shares the same store for simplicity.
 */
class TokenStore(context: Context) {
    private val prefs: SharedPreferences = EncryptedSharedPreferences.create(
        context,
        PREFS_NAME,
        MasterKey.Builder(context)
            .setKeyScheme(MasterKey.KeyScheme.AES256_GCM)
            .build(),
        EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
        EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
    )

    var serverUrl: String?
        get() = prefs.getString(KEY_SERVER_URL, null)
        set(value) = prefs.edit().putString(KEY_SERVER_URL, value).apply()

    val hasToken: Boolean get() = !prefs.getString(KEY_TOKEN, null).isNullOrEmpty()

    fun token(): String? = prefs.getString(KEY_TOKEN, null)

    fun saveToken(token: String?) {
        prefs.edit().apply {
            if (token.isNullOrEmpty()) remove(KEY_TOKEN) else putString(KEY_TOKEN, token)
        }.apply()
    }

    private companion object {
        const val PREFS_NAME = "radar-secure"
        const val KEY_SERVER_URL = "server_url"
        const val KEY_TOKEN = "bearer_token"
    }
}
