package app.aemu.core

/**
 * JNI entry points of the Rust/C++ core (native/rustcore).
 *
 * The library is optional on purpose: if it is not packaged for this ABI, [available] stays false
 * and the caller keeps its Kotlin implementation instead of failing the boot.
 */
internal object RustCore {
    private val loaded: Boolean = try {
        System.loadLibrary("aemu_core")
        true
    } catch (_: Throwable) {
        false
    }

    val available: Boolean get() = loaded

    /**
     * Known guest services in boot order. Each element is one step, fields separated by U+001F:
     * name, comma-separated alternates, socket to wait for, delay in ms, restart flag ("1"/"0").
     * Returns null when the native side could not build the array.
     */
    external fun initPlan(api: Int, zygote64: Boolean, hasAppProcess32: Boolean): Array<String>?
}
