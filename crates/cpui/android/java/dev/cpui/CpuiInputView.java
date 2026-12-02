package dev.cpui;

import android.content.Context;
import android.text.InputType;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;

/** 不可见的输入视图：CPUI 的输入框有焦点时由它取得焦点，向输入法提供连接。 */
final class CpuiInputView extends View {
    final InputMethodManager imm;
    /** CPUI 的输入框有焦点。 */
    boolean active;
    /** 输入框只收字母，见 {@link CpuiActivity#setLetterInput}。 */
    boolean letters;
    private CpuiInputConnection connection;

    CpuiInputView(Context context) {
        super(context);
        imm = context.getSystemService(InputMethodManager.class);
        setFocusable(true);
        setFocusableInTouchMode(true);
    }

    @Override
    public boolean onCheckIsTextEditor() {
        return active;
    }

    @Override
    public InputConnection onCreateInputConnection(EditorInfo info) {
        if (!active) {
            return null;
        }
        info.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
        if (letters) {
            // “可见的密码”这一类型让输入法切到英文键盘、每按一个字母立刻提交，不先组字。
            info.inputType |= InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD;
        }
        info.imeOptions = EditorInfo.IME_ACTION_DONE
                | EditorInfo.IME_FLAG_NO_FULLSCREEN
                | EditorInfo.IME_FLAG_NO_EXTRACT_UI;
        info.initialSelStart = 0;
        info.initialSelEnd = 0;
        connection = new CpuiInputConnection(this);
        return connection;
    }

    /** 输入中换到另一个输入框：清空缓冲区，让输入法重新开始。 */
    void restart() {
        if (!active) {
            return;
        }
        if (connection != null) {
            connection.reset();
        }
        imm.restartInput(this);
    }

    /** 开始文字输入并弹出键盘，或结束输入并收起键盘。 */
    void setActive(boolean on) {
        if (on) {
            if (!active) {
                active = true;
                requestFocus();
                imm.restartInput(this);
            }
            imm.showSoftInput(this, 0);
        } else if (active) {
            active = false;
            if (connection != null) {
                connection.reset();
            }
            imm.hideSoftInputFromWindow(getWindowToken(), 0);
            imm.restartInput(this);
        }
    }
}
