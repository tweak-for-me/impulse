package tweakforme.impulse

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AskTest {
    @Test
    fun readsThePagesMessages() {
        assertEquals(Ask.Scan, Ask.parse("scan"))
        assertEquals(Ask.Awake(true), Ask.parse("awake on"))
        assertEquals(Ask.Awake(false), Ask.parse("awake off"))
        assertEquals(Ask.Bars(0xFF090A09.toInt()), Ask.parse("bars #090a09"))
        assertEquals(Ask.Bars(0xFF090A09.toInt()), Ask.parse("bars #090a0980"))
    }

    @Test
    fun dropsWhatItDoesNotKnow() {
        listOf("", "open http://x", "bars", "bars rgb(9, 10, 9)", "bars #09a").forEach { assertNull(it, Ask.parse(it)) }
    }
}
