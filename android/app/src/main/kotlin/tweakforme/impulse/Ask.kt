package tweakforme.impulse

/** What the panel asks of the app, one message each (`web/panel/src/shared/shell.ts`). */
sealed interface Ask {
    data object Scan : Ask

    /** Keep the screen on: while a run is live. */
    data class Awake(val on: Boolean) : Ask

    /** The theme's bar face, opaque, for the system bars' strips. */
    data class Bars(val color: Int) : Ask

    companion object {
        fun parse(message: String): Ask? {
            val (kind, value) = message.split(' ', limit = 2).let { it[0] to it.getOrNull(1) }
            return when (kind) {
                "scan" -> Scan
                "awake" -> Awake(value == "on")
                "bars" -> hex(value)?.let(::Bars)
                else -> null
            }
        }

        // `#rrggbb` or `#rrggbbaa`: the strips stay opaque.
        private fun hex(value: String?): Int? =
            value?.removePrefix("#")?.takeIf { it.length == 6 || it.length == 8 }?.take(6)?.toIntOrNull(16)?.or(0xFF shl 24)
    }
}
