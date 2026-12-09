package tweakforme.impulse

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PairingTest {
    private val code = "0123456789abcdef0123456789abcdef"

    @Test
    fun takesImpulsesLinkToAPrivateAddress() {
        assertEquals(Pairing("http://192.168.8.107:8742", code), Pairing.parse("http://192.168.8.107:8742/#$code"))
        assertEquals(Pairing("http://10.0.0.2:8750", code), Pairing.parse(" http://10.0.0.2:8750/#$code\n"))
        assertEquals(Pairing("http://172.31.0.1:8742", code), Pairing.parse("http://172.31.0.1:8742/#$code"))
        assertEquals(Pairing("http://169.254.1.1:8742", code), Pairing.parse("http://169.254.1.1:8742/#$code"))
    }

    @Test
    fun writesTheOriginAsTheServerServesIt() {
        assertEquals("http://10.0.0.2:8742", Pairing.parse("http://010.0.0.02:08742/#$code")?.origin)
    }

    @Test
    fun refusesAnythingElse() {
        listOf(
            "https://192.168.1.2:8742/#$code",
            "http://8.8.8.8:8742/#$code",
            "http://127.0.0.1:8742/#$code",
            "http://172.32.0.1:8742/#$code",
            "http://192.169.0.1:8742/#$code",
            "http://192.168.1.256:8742/#$code",
            "http://192.168.1.2:70000/#$code",
            "http://192.168.1.2:0/#$code",
            "http://192.168.1.2/#$code",
            "http://192.168.1.2:8742/#${code.uppercase()}",
            "http://192.168.1.2:8742/#${code}0",
            "http://192.168.1.2:8742/x#$code",
            "http://example.com:8742/#$code",
            "http://user@192.168.1.2:8742/#$code",
            "",
        ).forEach { assertNull(it, Pairing.parse(it)) }
    }
}
