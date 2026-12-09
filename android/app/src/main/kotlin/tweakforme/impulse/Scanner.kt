package tweakforme.impulse

import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.updatePadding
import com.journeyapps.barcodescanner.CaptureActivity
import com.journeyapps.barcodescanner.DecoratedBarcodeView

/** zxing's scanner with its prompt above the navigation bar: windows run edge to edge from Android 15. */
class Scanner : CaptureActivity() {
    override fun initializeContent(): DecoratedBarcodeView {
        val scanner = super.initializeContent()
        val prompt = scanner.statusView
        val below = prompt.paddingBottom
        ViewCompat.setOnApplyWindowInsetsListener(prompt) { view, insets ->
            view.updatePadding(bottom = below + insets.getInsets(WindowInsetsCompat.Type.systemBars()).bottom)
            insets
        }
        return scanner
    }
}
