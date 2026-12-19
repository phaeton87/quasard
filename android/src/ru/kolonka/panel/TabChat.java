package ru.kolonka.panel;

import android.os.Handler;
import android.os.Looper;
import android.speech.tts.TextToSpeech;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.Locale;

/** Чат с помощником: те же интенты и мозг, что у колонки. */
public class TabChat {

    private final MainActivity host;
    private LinearLayout list;
    private ScrollView scroll;
    private EditText input;
    private Button send;
    private Button jump;
    private CheckBox say;
    private TextView hint;
    private View failureCard;
    private TextToSpeech tts;
    private boolean ttsReady;
    private static final String[] LEVELS = {"none", "low", "high", "max"};
    private static final String[] NAMES = {"Выключены", "Низкий", "Высокий", "Максимальный"};
    private final Handler ui = new Handler(Looper.getMainLooper());
    private Button effortButton, stop;
    private int level = -1;
    private int revision;
    private boolean saving;
    private boolean closed;
    private Ask active;
    private boolean seeded;
    private boolean initialScrollPending = true;

    TabChat(MainActivity host) {
        this.host = host;
    }

    void bind(View root) {
        list = root.findViewById(R.id.chatList);
        scroll = root.findViewById(R.id.chatScroll);
        input = root.findViewById(R.id.chatInput);
        send = root.findViewById(R.id.chatSend);
        stop = root.findViewById(R.id.chatStop);
        stop.setOnClickListener(v -> cancel());
        effortButton = root.findViewById(R.id.chatEffort);
        effortButton.setOnClickListener(v -> chooseEffort());
        jump = root.findViewById(R.id.chatJump);
        jump.setOnClickListener(v -> {
            if (jump.hasFocus()) scroll.requestFocus();
            scrollBottom();
        });
        scroll.setOnScrollChangeListener((v, x, y, oldX, oldY) -> syncLatest());
        scroll.addOnLayoutChangeListener((v, l, t, r, b, ol, ot, or, ob) -> syncLatest());
        say = root.findViewById(R.id.chatSay);
        hint = root.findViewById(R.id.chatHint);
        root.findViewById(R.id.chatExamples).setOnClickListener(v -> showExamples());
        say.setChecked(Prefs.sayOut(host));
        say.setOnCheckedChangeListener((v, on) -> Prefs.setSayOut(host, on));
        send.setOnClickListener(v -> ask());
        input.setOnEditorActionListener((v, actionId, event) -> {
            boolean submit = actionId == android.view.inputmethod.EditorInfo.IME_ACTION_SEND
                    || (event != null && event.getAction() == android.view.KeyEvent.ACTION_DOWN
                        && event.getKeyCode() == android.view.KeyEvent.KEYCODE_ENTER);
            if (submit) ask();
            return submit;
        });
        input.addTextChangedListener(new android.text.TextWatcher() {
            @Override public void beforeTextChanged(CharSequence s, int start, int count, int after) {}
            @Override public void onTextChanged(CharSequence s, int start, int before, int count) { renderSend(); }
            @Override public void afterTextChanged(android.text.Editable s) {}
        });
        renderSend();
        tts = new TextToSpeech(host, status -> {
            if (!closed && status == TextToSpeech.SUCCESS) {
                tts.setLanguage(Locale.forLanguageTag("ru-RU"));
                ttsReady = true;
            }
        });
    }

    /** Чат при входе начинается пустым, хотя /data отдаёт последние реплики — сеем их в прямом порядке. */
    void seed(JSONObject data, int requestRevision) {
        // Не даём старому /data откатить выбор, сделанный во время загрузки.
        if (!saving && requestRevision == revision) {
            JSONObject settings = data.optJSONObject("settings");
            level = levelIndex(settings == null ? "" : settings.optString("chat_reasoning"));
            renderSend();
        }
        if (seeded || list == null || list.getChildCount() > 0) return;
        seeded = true;
        JSONArray history = data == null ? null : data.optJSONArray("history");
        if (history == null) return;
        for (int i = history.length() - 1; i >= 0; i--) {
            JSONObject h = history.optJSONObject(i);
            if (h != null) addBubble("user".equals(h.optString("role")), h.optString("content", ""));
        }
        onShown();
    }

    void onShown() {
        if (initialScrollPending && seeded && scroll.isShown()) {
            initialScrollPending = false;
            scrollBottom();
        }
    }

    int effortRevision() { return revision; }

    private static int levelIndex(String id) {
        for (int i = 0; i < LEVELS.length; i++) if (LEVELS[i].equals(id)) return i;
        return -1;
    }

    private static String responder(JSONObject event) {
        String source = event.optString("source", "Колонка");
        if ("Qwen4".equals(source)) return "Qwen4 · резерв";
        int i = levelIndex(event.optString("reasoning_effort"));
        if (!"DeepSeek Flash".equals(source) || i < 0) return source;
        return source + " · " + (i == 0 ? "без рассуждений" : NAMES[i].toLowerCase(Locale.ROOT) + " уровень");
    }

    private boolean alive() {
        return !closed && !host.isFinishing() && !host.isDestroyed();
    }

    private void chooseEffort() {
        if (level < 0 || saving || active != null) return;
        new android.app.AlertDialog.Builder(host, R.style.NoteDialog)
                .setTitle("Рассуждения DeepSeek Flash")
                .setSingleChoiceItems(NAMES, level, (dialog, which) -> {
                    dialog.dismiss();
                    if (which != level && level >= 0 && active == null && !saving) saveEffort(which);
                })
                .setNegativeButton("Отмена", null).show();
    }

    private void saveEffort(int choice) {
        saving = true;
        renderSend();
        new Thread(() -> {
            try {
                host.api().saveEffort(LEVELS[choice]);
                ui.post(() -> {
                    if (!alive()) return;
                    revision++;
                    level = choice;
                    saving = false;
                    renderSend();
                });
            } catch (Api.ApiException error) {
                ui.post(() -> {
                    if (!alive()) return;
                    saving = false;
                    renderSend();
                    if (error.code == 401) host.relaunchLogin();
                    else Ui.toast(host, "Не удалось сохранить уровень рассуждений");
                });
            }
        }, "chat-settings").start();
    }

    private void renderSend() {
        boolean draft = !input.getText().toString().trim().isEmpty();
        boolean busy = active != null;
        send.setVisibility(busy ? View.GONE : View.VISIBLE);
        send.setEnabled(!busy && !saving && draft);
        stop.setVisibility(busy ? View.VISIBLE : View.GONE);
        effortButton.setVisibility(level >= 0 ? View.VISIBLE : View.GONE);
        effortButton.setEnabled(!busy && !saving);
        if (level >= 0) {
            String title = saving ? "Сохраняю…" : "Рассуждения · " + NAMES[level].toLowerCase(Locale.ROOT);
            if (!title.contentEquals(effortButton.getText())) effortButton.setText(title);
            effortButton.setContentDescription("Рассуждения DeepSeek Flash. " + (saving ? title : NAMES[level]));
        }
        Button ask = host.findViewById(R.id.homeAsk);
        String action = draft ? "К черновику" : "Спросить";
        if (!action.contentEquals(ask.getText())) ask.setText(action);
    }

    boolean prefillFromHelp(String phrase) {
        boolean empty = input.getText().toString().trim().isEmpty();
        if (empty) input.setText(phrase);
        input.requestFocus();
        input.setSelection(input.length());
        return empty;
    }

    private void showExamples() {
        String[] labels = {"Планы на сегодня", "Очередь ЗГПД", "Найти заметку"};
        String[] sample = {"Что у меня сегодня?", "Что дальше в очереди ЗГПД?", "Найди заметку про "};
        new android.app.AlertDialog.Builder(host, R.style.NoteDialog)
                .setTitle("Примеры команд")
                .setItems(labels, (dialog, which) -> {
                    if (input.getText().toString().trim().isEmpty()) input.setText(sample[which]);
                    input.requestFocus();
                    input.setSelection(input.length());
                })
                .setNegativeButton("Закрыть", null).show();
    }

    private void ask() { ask(input.getText().toString().trim(), false); }

    private void ask(String text, boolean retry) {
        if (text.isEmpty() || active != null || saving || !alive()) return;
        if (failureCard != null) { list.removeView(failureCard); failureCard = null; }
        if (!retry) {
            input.setText("");
            addBubble(true, text);
        }
        active = new Ask(text);
        stop.setText("Не ждать");
        renderSend();
        scrollBottom();
        new Thread(active, "chat-answer").start();
    }

    private void cancel() {
        Ask ask = active;
        if (ask == null) return;
        ask.request.cancel();
        ask.flush();
        boolean follow = atLatest();
        if (ask.partial) ask.bubble.notice("Генерация остановлена.");
        else ask.bubble.body.setText("Ожидание остановлено. Команда могла выполниться. Проверь результат перед повтором.");
        ask.finish(follow);
    }

    private final class Ask implements Runnable {
        final String text;
        final boolean speakRequested = say.isChecked();
        final String effort = level < 0 ? null : LEVELS[level];
        final Bubble bubble = addBubble(false, "Жду ответа…");
        final Api.ChatRequest request = new Api.ChatRequest(this::queue);
        final StringBuilder pending = new StringBuilder();
        final Runnable redraw = this::flush;
        String source;
        boolean partial;

        Ask(String text) { this.text = text; }

        @Override public void run() {
            try {
                JSONObject result = host.api().ask(text, speakRequested, effort, request);
                ui.post(() -> complete(result));
            } catch (Api.ApiException error) {
                ui.post(() -> failed(error));
            }
        }

        // Объединяем короткие фрагменты, чтобы не пересчитывать весь экран на каждом токене.
        synchronized void queue(JSONObject event) {
            if (event.has("source")) source = responder(event);
            String part = event.optString("text");
            if (part.isEmpty()) return;
            boolean first = pending.length() == 0;
            pending.append(part);
            if (first) ui.postDelayed(redraw, 50);
        }

        void flush() {
            if (active != this || !alive()) return;
            String chunk;
            synchronized (this) {
                if (pending.length() == 0) return;
                chunk = pending.toString();
                pending.setLength(0);
                if (source != null) {
                    bubble.label.setText(source);
                    source = null;
                }
            }
            boolean follow = atLatest();
            if (!partial) {
                partial = true;
                stop.setText("Остановить");
                bubble.body.setText("");
            }
            bubble.body.append(chunk);
            settleScroll(follow);
        }

        void finish(boolean follow) {
            ui.removeCallbacks(redraw);
            active = null;
            renderSend();
            settleScroll(follow);
        }

        void complete(JSONObject result) {
            if (active != this || !alive()) return;
            boolean follow = atLatest();
            String answer = result.optString("answer", "");
            bubble.label.setText(responder(result));
            bubble.body.setText(answer.isEmpty() ? "Ответ пуст." : answer);
            finish(follow);
            if (speakRequested && say.isChecked() && !result.optBoolean("spoken") && !answer.isEmpty())
                speak(result.optString("speech", answer));
        }

        void failed(Api.ApiException error) {
            if (active != this || !alive()) return;
            if (error.code == 401) { host.relaunchLogin(); return; }
            flush();
            boolean follow = atLatest();
            if (partial) bubble.notice("Ответ прерван.");
            else list.removeView(bubble.row);
            showFailure(text, error, partial);
            finish(follow);
        }
    }

    private void showFailure(String text, Api.ApiException error, boolean partial) {
        boolean uncertain = error.code <= 0 || error.code >= 500;
        LinearLayout row = Ui.row(host);
        row.setOrientation(LinearLayout.VERTICAL);
        row.setGravity(Gravity.START);
        if (!partial) {
            TextView label = Ui.text(host, uncertain ? "Ответ не получен" : "Запрос не принят", false, true);
            label.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
            row.addView(label);
            row.addView(Ui.text(host, uncertain
                    ? "Команда могла выполниться. Проверь результат перед повтором."
                    : error.getMessage(), true, false));
        }
        Button tryAgain = Ui.button(host, "Повторить", "tiny");
        tryAgain.setMinHeight(Ui.dp(host, 48));
        tryAgain.setOnClickListener(v -> {
            if (active != null || saving) return;
            if (partial || !uncertain) ask(text, true);
            else new android.app.AlertDialog.Builder(host, R.style.NoteDialog)
                    .setMessage("Ответ не получен. Команда могла выполниться. Отправить повторно?")
                    .setPositiveButton("Повторить", (dialog, which) -> ask(text, true))
                    .setNegativeButton("Отмена", null).show();
        });
        row.addView(tryAgain);
        list.addView(row);
        failureCard = row;
    }

    private final class Bubble {
        final LinearLayout row;
        final TextView label, body;

        Bubble(LinearLayout row, TextView label, TextView body) {
            this.row = row;
            this.label = label;
            this.body = body;
        }

        void notice(String message) {
            TextView status = Ui.text(host, message, true, false);
            status.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
            ((LinearLayout) body.getParent()).addView(status);
        }
    }

    private Bubble addBubble(boolean user, String text) {
        int pad = Ui.dp(host, 14);
        LinearLayout bubble = new LinearLayout(host);
        bubble.setOrientation(LinearLayout.VERTICAL);
        bubble.setBackgroundResource(user ? R.drawable.bubble_user : R.drawable.bubble_ai);
        bubble.setPadding(pad, pad, pad, pad);
        TextView label = new TextView(host);
        label.setText(user ? "Ты" : "Колонка");
        label.setTextSize(13f);
        label.setTypeface(null, android.graphics.Typeface.BOLD);
        label.setTextColor(host.getColor(user ? R.color.onAccent : R.color.homeSignal));
        bubble.addView(label);
        TextView body = new TextView(host);
        body.setText(text);
        body.setTextSize(16f);
        body.setLineSpacing(Ui.dp(host, 2), 1f);
        body.setTextColor(host.getColor(user ? R.color.onAccent : R.color.text));
        body.setTextIsSelectable(true);
        body.setMaxWidth((int) (host.getResources().getDisplayMetrics().widthPixels * 0.78f) - 2 * pad);
        bubble.addView(body);

        LinearLayout wrap = new LinearLayout(host);
        wrap.setOrientation(LinearLayout.HORIZONTAL);
        wrap.setGravity(user ? Gravity.END : Gravity.START);
        wrap.setLayoutParams(new LinearLayout.LayoutParams(-1, -2));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-2, -2);
        lp.topMargin = Ui.dp(host, 10);
        wrap.addView(bubble, lp);
        list.addView(wrap);
        hint.setVisibility(View.GONE);
        return new Bubble(wrap, label, body);
    }

    private void speak(String text) {
        if (ttsReady) tts.speak(text, TextToSpeech.QUEUE_FLUSH, null, "panel");
    }

    private boolean atLatest() {
        return scroll.getChildAt(0).getHeight() - scroll.getHeight() - scroll.getScrollY() <= Ui.dp(host, 48);
    }

    private void syncLatest() {
        if (scroll.isShown() && scroll.getHeight() > 0) {
            int target = list.getChildCount() == 0 || atLatest() ? View.GONE : View.VISIBLE;
            if (jump.getVisibility() != target) jump.setVisibility(target);
        }
    }

    private void settleScroll(boolean follow) {
        if (follow) scrollBottom();
        else scroll.post(() -> syncLatest());
    }

    private void scrollBottom() {
        // Берём высоту после измерения новых реплик. Скрытая вкладка не меняет позицию чтения.
        scroll.getViewTreeObserver().addOnPreDrawListener(new android.view.ViewTreeObserver.OnPreDrawListener() {
            @Override public boolean onPreDraw() {
                scroll.getViewTreeObserver().removeOnPreDrawListener(this);
                if (scroll.isShown() && list.getChildCount() > 0) {
                    scroll.scrollTo(0, Math.max(0, scroll.getChildAt(0).getHeight() - scroll.getHeight()));
                    syncLatest();
                }
                return true;
            }
        });
        scroll.invalidate();
    }

    void shutdown() {
        closed = true;
        if (active != null) active.request.cancel();
        active = null;
        ui.removeCallbacksAndMessages(null);
        if (tts != null) {
            tts.stop();
            tts.shutdown();
        }
    }
}
