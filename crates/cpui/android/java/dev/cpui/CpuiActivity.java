package dev.cpui;

import android.app.NativeActivity;
import android.os.Bundle;
import android.view.ViewGroup;

/**
 * A {@link NativeActivity} that lets input methods compose text, such as pinyin, into CPUI text
 * inputs.
 *
 * <p>Declare it in the manifest in place of {@code android.app.NativeActivity}.
 */
public class CpuiActivity extends NativeActivity {
    private CpuiInputView input;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        input = new CpuiInputView(this);
        addContentView(input, new ViewGroup.LayoutParams(1, 1));
    }

    /** Starts text input and shows the keyboard, or stops it; called from native code. */
    public void setTextInput(boolean on) {
        runOnUiThread(() -> input.setActive(on));
    }

    /** Restarts text input when focus moves to another text input; called from native code. */
    public void restartTextInput() {
        runOnUiThread(() -> input.restart());
    }

    /**
     * Sets whether text inputs take letters as they are typed: the input method shows a Latin
     * keyboard and commits each letter at once, instead of composing words. For a search field
     * that filters by pinyin or initials with every key. Off by default; takes effect at once,
     * also for an input that has the focus. An application calls it through JNI.
     */
    public void setLetterInput(boolean letters) {
        runOnUiThread(() -> {
            input.letters = letters;
            input.restart();
        });
    }
}
