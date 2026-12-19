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

    private Workspace desk;
    private Button topics, earlier, today;
    private View tools;
    private boolean modern, more;
    private boolean changed;
    boolean privateMode;
    long topic;
    private long first, last, epoch;
    private int sequence, topicRevision;
    private boolean suspended;
    private View chatRoot;
    private String panelSession = "";
    private final java.util.Set<Long> knownTopics = new java.util.HashSet<>();
    private final java.util.TreeMap<Long,View> rendered = new java.util.TreeMap<>();
    int topicRevision() { return topicRevision; }
    boolean suspended() { return suspended; }

    // Keep the transport attached while a settings screen is open. Nothing
    // buffered on it may appear or speak before /data revalidates this login.
    void pause() {
        if (closed) return;
        suspended = true;
        ++sequence;
        if (tts != null) tts.stop();
        if (chatRoot.getVisibility()==View.VISIBLE) chatRoot.setVisibility(View.INVISIBLE);
        desk.reset();
    }

    private void abandon() {
        if (active != null) {
            active.request.cancel();
            ui.removeCallbacks(active.redraw);
            active = null;
        }
    }

    private void unavailable(long id) {
        drafts.remove(id);
        positions.remove(id);
        knownTopics.remove(id);
        if (id != topic) return;
        abandon();
        desk.reset();
        clear();
        topic = 0;
        topics.setText("Темы · Быстрый чат");
        input.setText(drafts.get(0L));
        renderSend();
        Ui.toast(host, "Тема недоступна");
        page(false,0);
    }
    private final java.util.Map<Long,String> drafts = new java.util.HashMap<>();
    private final java.util.Map<Long,Integer> positions = new java.util.HashMap<>();
    private final java.util.ArrayList<JSONObject> recent = new java.util.ArrayList<>();

    boolean openTasks() {
        if (!modern || !alive()) return false;
        desk.open(true, "");
        return true;
    }

    void reply(String s) {
        Runnable apply = () -> input.setText("По поводу «" + s.substring(0,Math.min(300,s.length())) + "» — ");
        if (input.length()>0) desk.confirm("Заменить черновик?",apply); else apply.run();
    }

    void topicChanged(long id, String action, String title) {
        if (topic==id && action.equals("rename")) topics.setText("Темы · "+title);
        if (action.equals("delete")) unavailable(id);
        else if (topic==id && action.equals("archive")) {
            cancel();
            switchTopic(0,"Быстрый чат",0);
        }
    }

    boolean switchTopic(long id, String title, long anchor) {
        if (!alive()) return false;
        if (active != null) { Ui.toast(host,"Сначала останови ответ"); return false; }
        if (!privateMode && topic>=0) {
            drafts.put(topic,input.getText().toString());
            positions.put(topic,scroll.getScrollY());
        }
        clear();
        topic = id;
        topics.setText("Темы · "+(privateMode ? "Без истории" : title));
        input.setText(drafts.get(id));
        page(false,anchor);
        return true;
    }

    private void clear() {
        ++sequence;
        ++topicRevision;
        changed = false;
        rendered.clear();
        recent.clear();
        list.removeAllViews();
        hint.setVisibility(View.VISIBLE);
        first = last = 0;
        earlier = null;
        more = false;
        failureCard = null;
        if (tts != null) tts.stop();
        question = null;
    }

    private void page(boolean older, long anchor) {
        if (privateMode || topic<0 || active!=null || !modern || !alive()) return;
        int token = ++sequence;
        fetchPage(token, older, anchor, older?first:0, new java.util.ArrayList<>());
    }

    private void fetchPage(int token, boolean older, long anchor, long before,
                           java.util.ArrayList<JSONArray> batches) {
        final long requestedTopic = topic;
        final String session = panelSession;
        JSONObject req = Workspace.json("action","page","topic",requestedTopic,"before",before,"anchor",anchor);
        desk.post("/chat",req,result -> {
            if (sequence!=token || active!=null || !alive()) return;
            JSONArray items = result.optJSONArray("messages");
            if (items==null) return;
            boolean empty = last==0;
            long start = items.length()==0 ? 0 : items.optJSONObject(0).optLong("id");
            // Catch up if a second client appended over a page while this
            // client was offline. Only a server page advances the cursor.
            if (!empty && !older && start>last && result.optBoolean("more") && (before==0 || start<before)) {
                batches.add(items);
                fetchPage(token,false,0,start,batches);
                return;
            }
            int height = list.getHeight(), y = scroll.getScrollY();
            boolean follow = atLatest();
            if (batches.isEmpty() && !empty && !older && items.length()>0
                    && items.optJSONObject(items.length()-1).optLong("id")<=last) return;
            if (earlier != null) { list.removeView(earlier); earlier=null; }
            long previous = last;
            batches.add(items);
            java.util.Collections.reverse(batches);
            for (JSONArray batch : batches) for (int i=0;i<batch.length();i++) {
                JSONObject m = batch.optJSONObject(i);
                long id = m.optLong("id");
                if (first==0 || id<first) first = id;
                last = Math.max(last,id);
                if (rendered.containsKey(id)) continue;
                boolean user = "user".equals(m.optString("role"));
                Bubble b = addBubble(user,m.optString("content"));
                java.util.Map.Entry<Long,View> next = rendered.higherEntry(id);
                if (next != null) {
                    list.removeView(b.row);
                    list.addView(b.row,list.indexOfChild(next.getValue()));
                }
                rendered.put(id,b.row);
                decorate(b,id,(user?"Ты":responder(m))+" · "+java.text.DateFormat.getDateTimeInstance(
                        java.text.DateFormat.SHORT,java.text.DateFormat.SHORT).format(new java.util.Date((long)(m.optDouble("created")*1000))));
                sources(b,m);
            }
            if (older || empty) more = result.optBoolean("more");
            if (more) {
                earlier = Ui.button(host,"Показать предыдущие","tiny");
                earlier.setOnClickListener(v -> page(true,0));
                list.addView(earlier,0);
            }
            if (older) restoreAfterLayout(token,y,height);
            else if (empty && positions.containsKey(topic) && anchor==0) {
                int target = positions.get(topic);
                restoreAfterLayout(token,target,-1);
            } else if (follow || empty) scrollBottom();
            else {
                if (last>previous) changed=true;
                syncLatest();
            }
        }, error -> {
            if (!alive() || !modern || !session.equals(panelSession)) return;
            // Missing topics cannot be reused. Their revocation applies even
            // when the user has started a request since this page was sent.
            // A missing source alone does not imply the whole topic is gone.
            if (requestedTopic>0 && error.code==404 && anchor==0) {
                unavailable(requestedTopic);
                return;
            }
            if (sequence!=token || active!=null) return;
            Ui.toast(host,error.getMessage());
            if (anchor>0 && error.code==404) page(false,0);
        });
    }

    private void restoreAfterLayout(int token, int y, int oldHeight) {
        scroll.getViewTreeObserver().addOnPreDrawListener(new android.view.ViewTreeObserver.OnPreDrawListener() {
            @Override public boolean onPreDraw() {
                scroll.getViewTreeObserver().removeOnPreDrawListener(this);
                if (sequence==token && alive()) {
                    scroll.scrollTo(0, y+(oldHeight<0?0:list.getHeight()-oldHeight));
                    syncLatest();
                }
                return true;
            }
        });
        scroll.invalidate();
    }

    private void decorate(Bubble b, long id, String label) {
        b.label.setText(label+"   ···");
        b.label.setMinHeight(Ui.dp(host,36));
        b.label.setOnClickListener(v -> desk.message(b.body.getText().toString(),id));
        b.label.setContentDescription(label+". Действия с сообщением");
        android.text.util.Linkify.addLinks(b.body,java.util.regex.Pattern.compile("https?://[^\\s<>\"']+"),null);
        String s = b.body.getText().toString();
        if (s.contains("\u0060\u0060\u0060")) {
            android.text.SpannableString styled = new android.text.SpannableString(b.body.getText());
            java.util.regex.Matcher code = java.util.regex.Pattern.compile("\u0060{3}[\\s\\S]+?\u0060{3}").matcher(s);
            while (code.find()) styled.setSpan(new android.text.style.TypefaceSpan("monospace"),code.start(),code.end(),33);
            b.body.setText(styled);
        }
    }

    private void sources(Bubble bubble, JSONObject message) {
        JSONArray items = message.optJSONArray("sources");
        if (items==null) return;
        LinearLayout box = (LinearLayout)bubble.body.getParent();
        for (int i=0;i<items.length();i++) {
            JSONObject item = items.optJSONObject(i);
            if (item==null) continue;
            long mid = item.optLong("message");
            Button link = Ui.button(host,mid>0?"Открыть источник":"Источник недоступен","tiny");
            link.setEnabled(mid>0);
            link.setOnClickListener(v -> switchTopic(item.optLong("topic"),"Источник",mid));
            box.addView(link);
        }
    }

    private JSONObject options() {
        if (!modern) return new JSONObject();
        boolean temp = privateMode || topic<0;
        return Workspace.json("request_id",java.util.UUID.randomUUID().toString(),"topic",Math.max(0,topic),
                "temporary",temp,"recent",temp ? new JSONArray(recent) : null);
    }

    TabChat(MainActivity host) {
        this.host = host;
    }

    void bind(View root) {
        chatRoot = root;
        list = root.findViewById(R.id.chatList);
        scroll = root.findViewById(R.id.chatScroll);
        input = root.findViewById(R.id.chatInput);
        desk = new Workspace(host,this);
        tools = root.findViewById(R.id.chatTools);
        View subtitle = host.findViewById(R.id.homeSummaryFreshness);
        LinearLayout parent = (LinearLayout)subtitle.getParent();
        today = Ui.button(host,"Поручения","tiny");
        today.setVisibility(View.GONE);
        today.setOnClickListener(v -> openTasks());
        parent.addView(today,parent.indexOfChild(subtitle)+1);
        topics = root.findViewById(R.id.chatTopics);
        topics.setOnClickListener(v -> desk.open(false,""));
        root.findViewById(R.id.chatTasks).setOnClickListener(v -> desk.open(true,input.getText().toString()));
        send = root.findViewById(R.id.chatSend);
        stop = root.findViewById(R.id.chatStop);
        stop.setOnClickListener(v -> cancel());
        effortButton = root.findViewById(R.id.chatEffort);
        effortButton.setOnClickListener(v -> chooseEffort());
        jump = root.findViewById(R.id.chatJump);
        jump.setOnClickListener(v -> {
            changed = false;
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
    void seed(JSONObject data, int requestRevision, int requestedTopicRevision) {
        if (closed || !host.sameSession()) return;
        // Не даём старому /data откатить выбор, сделанный во время загрузки.
        if (!saving && requestRevision == revision) {
            JSONObject settings = data.optJSONObject("settings");
            level = levelIndex(settings == null ? "" : settings.optString("chat_reasoning"));
            renderSend();
        }
        JSONObject config = data.optJSONObject("settings");
        boolean enabled = config != null && config.optInt("workspace")==4;
        String session = enabled ? config.optString("panel_session") : "";
        if (modern && (!enabled || !session.equals(panelSession) || epoch != config.optLong("chat_epoch")
                || privateMode != config.optBoolean("chat_private"))) {
            desk.reset();
            abandon();
            drafts.clear();
            positions.clear();
            knownTopics.clear();
            topic = 0;
            clear();
            input.setText("");
            seeded = false;
        }
        modern = enabled;
        panelSession = session;
        if (suspended) {
            suspended = false;
            host.restoreChatVisibility();
            renderSend();
        }
        tools.setVisibility(enabled ? View.VISIBLE : View.GONE);
        today.setVisibility(enabled ? View.VISIBLE : View.GONE);
        String caption = data.optString("task_summary","Поручения и шаблоны");
        if (!caption.contentEquals(today.getText())) today.setText(caption);
        if (enabled) {
            epoch = config.optLong("chat_epoch");
            privateMode = config.optBoolean("chat_private");
            if (!seeded) topics.setText(privateMode ? "Темы · Без истории" : "Темы · Быстрый чат");
            seeded = true;
            renderSend();
            JSONArray topicIds = config.optJSONArray("topic_ids");
            if (topicIds != null && requestedTopicRevision == topicRevision) {
                java.util.Set<Long> valid = new java.util.HashSet<>();
                valid.add(0L);
                for (int i=0;i<topicIds.length();i++) valid.add(topicIds.optLong(i));
                // A search or source dialog can still show a deleted topic
                // even when the reader is in a different conversation.
                if (!valid.containsAll(knownTopics)) desk.reset();
                knownTopics.clear();
                knownTopics.addAll(valid);
                drafts.keySet().retainAll(valid);
                positions.keySet().retainAll(valid);
                if (topic>0 && !valid.contains(topic)) { unavailable(topic); return; }
            }
            if (active != null) active.resumeUi();
            if (scroll.isShown()) page(false,0);
            return;
        }
        if (active != null) active.resumeUi();
        if (seeded || list == null || list.getChildCount() > 0) return;
        seeded = true;
        renderSend();
        JSONArray history = data == null ? null : data.optJSONArray("history");
        if (history == null) return;
        for (int i = history.length() - 1; i >= 0; i--) {
            JSONObject h = history.optJSONObject(i);
            if (h != null) addBubble("user".equals(h.optString("role")), h.optString("content", ""));
        }
        onShown();
    }

    void onShown() {
        if (modern) { page(false,0); return; }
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
        return !closed && !suspended && host.sameSession();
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
                    if (closed || !host.sameSession()) return;
                    revision++;
                    level = choice;
                    saving = false;
                    renderSend();
                });
            } catch (Api.ApiException error) {
                ui.post(() -> {
                    if (closed || !host.sameSession()) return;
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
        send.setEnabled(!busy && !saving && draft && seeded && !suspended);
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
        if (text.isEmpty() || active != null || saving || !alive() || !seeded) return;
        if (failureCard != null) { list.removeView(failureCard); failureCard = null; }
        if (!retry) {
            input.setText("");
            question = addBubble(true, text);
            if (modern) decorate(question,0,"Ты");
        }
        ++sequence;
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
        if (ask.opts.has("request_id"))
            desk.post("/chat",Workspace.json("action","stop","request_id",ask.opts.optString("request_id")),r -> {});
        ask.flush();
        boolean follow = atLatest();
        if (ask.partial) ask.bubble.notice("Генерация остановлена.");
        else ask.bubble.body.setText("Ожидание остановлено. Команда могла выполниться. Проверь результат перед повтором.");
        ask.finish(follow);
    }

    private Bubble question;

    private final class Ask implements Runnable {
        final JSONObject opts = options();
        final String text;
        final boolean speakRequested = say.isChecked();
        final String effort = level < 0 ? null : LEVELS[level];
        final Bubble bubble = addBubble(false, "Жду ответа…");
        final Api.ChatRequest request = new Api.ChatRequest(this::queue);
        final StringBuilder pending = new StringBuilder();
        final Runnable redraw = this::flush;
        String source;
        volatile boolean partial;
        JSONObject deferred;
        Api.ApiException deferredError;

        void resumeUi() {
            if (deferred != null) complete(deferred);
            else if (deferredError != null) failed(deferredError);
            else flush();
        }

        Ask(String text) { this.text = text; }

        @Override public void run() {
            try {
                JSONObject result = host.api().ask(text, speakRequested, effort, request, opts);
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
            if (first) {
                if (partial) ui.postDelayed(redraw, 50);
                else ui.post(redraw);
            }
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
                bubble.body.setText(chunk, TextView.BufferType.EDITABLE);
            } else bubble.body.append(chunk);
            settleScroll(follow);
        }

        void finish(boolean follow) {
            ui.removeCallbacks(redraw);
            active = null;
            renderSend();
            settleScroll(follow);
        }

        void complete(JSONObject result) {
            if (active != this) return;
            if (suspended) { deferred = result; return; }
            if (!alive()) return;
            boolean follow = atLatest();
            String answer = result.optString("answer", "");
            bubble.label.setText(responder(result));
            bubble.body.setText(answer.isEmpty() ? "Ответ пуст." : answer);
            if (modern) {
                long id = result.optLong("message_id");
                decorate(bubble,id,responder(result));
                sources(bubble,result);
                if (id>0) {
                    if (question!=null) {
                        decorate(question,id-1,"Ты");
                        rendered.put(id-1,question.row);
                    }
                    rendered.put(id,bubble.row);
                } else if (privateMode || topic<0) {
                    recent.add(Workspace.json("role","user","content",text));
                    recent.add(Workspace.json("role","assistant","content",answer));
                    while (recent.size()>8) recent.remove(0);
                }
            }
            finish(follow);
            if (modern && result.optLong("message_id")>0 && scroll.isShown()) page(false,0);
            if (deferred == null && speakRequested && say.isChecked() && !result.optBoolean("spoken") && !answer.isEmpty())
                speak(result.optString("speech", answer));
        }

        void failed(Api.ApiException error) {
            if (active != this || closed || !host.sameSession()) return;
            if (error.code == 401) { host.relaunchLogin(); return; }
            if (suspended) { deferredError = error; return; }
            if (topic>0 && error.code == 404) { unavailable(topic); return; }
            // A revoked transfer can close the socket and return 409 from
            // resume. Recheck access now, even while a sheet is showing.
            if (modern && (error.code == 409 || error.code == 0)) host.refresh();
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
            else desk.confirm("Ответ не получен. Команда могла выполниться. Отправить повторно?", () -> {
                if (failureCard==row) ask(text,true);
            });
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
            if (target==View.GONE) changed=false;
            jump.setContentDescription(changed ? "Есть новые сообщения" : "К последним репликам");
            if (jump.getVisibility() != target) jump.setVisibility(target);
        }
    }

    private void settleScroll(boolean follow) {
        if (follow) scrollBottom();
        else scroll.post(() -> syncLatest());
    }

    private void scrollBottom() {
        int version = topicRevision;
        // Берём высоту после измерения новых реплик. Скрытая вкладка не меняет позицию чтения.
        scroll.getViewTreeObserver().addOnPreDrawListener(new android.view.ViewTreeObserver.OnPreDrawListener() {
            @Override public boolean onPreDraw() {
                scroll.getViewTreeObserver().removeOnPreDrawListener(this);
                if (version==topicRevision && alive() && scroll.isShown() && list.getChildCount() > 0) {
                    scroll.scrollTo(0, Math.max(0, scroll.getChildAt(0).getHeight() - scroll.getHeight()));
                    syncLatest();
                }
                return true;
            }
        });
        scroll.invalidate();
    }

    void shutdown() {
        if (closed) return;
        closed = true;
        drafts.clear();
        positions.clear();
        clear();
        input.setText("");
        if (desk != null) desk.reset();
        abandon();
        ui.removeCallbacksAndMessages(null);
        if (tts != null) {
            tts.stop();
            tts.shutdown();
        }
    }
}
