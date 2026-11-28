package io.nativeblocks.runtime.localization

import io.nativeblocks.runtime.ffi.LocalizationStateManager
import io.nativeblocks.runtime.ffi.NativeRuntimeClientManager

internal class LocalizationUseCase(
    private val runtimeClient: NativeRuntimeClientManager,
    private val stateManager: LocalizationStateManager,
) {

    private val client get() = runtimeClient.localizationClient

    suspend fun setLocalization(languageCode: String, fallback: String) {
        runCatching { client.setLanguage(languageCode, fallback) }
    }

    fun translate(key: String, values: Map<String, String>): Result<String?> {
        return runCatching { stateManager.translate(key, values) }
    }
}
