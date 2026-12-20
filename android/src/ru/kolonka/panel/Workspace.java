package ru.kolonka.panel;

import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import org.json.JSONArray;
import org.json.JSONObject;

import java.text.DateFormat;
import java.util.Date;
import java.util.function.Consumer;

/** The server lists applicable operations and checks the revision again on every write. */
final class Workspace {
    final MainActivity host;
    final TabChat chat;
    private android.app.Dialog dialog;
    private AlertDialog editor;
    private LinearLayout body;
    private ScrollView scroll;
    private EditText field;
    private TextView error;
    private int generation;
    private boolean tasks, busy, attention;
    private String draft = "";

    Workspace(MainActivity host, TabChat chat) { this.host = host; this.chat = chat; }

    static JSONObject json(Object... pairs) {
        JSONObject obj = new JSONObject();
        try {
            for (int i = 0; i < pairs.length; i += 2) obj.put((String)pairs[i], pairs[i + 1]);
        } catch (org.json.JSONException e) { throw new IllegalArgumentException(e); }
        return obj;
    }

    void reset() {
        ++generation;
        if (editor != null) editor.dismiss();
        editor = null;
        if (body != null) body.removeAllViews();
        if (field != null) field.setText("");
        if (dialog != null) dialog.dismiss();
        dialog = null;
        draft = "";
    }

    void post(String path, JSONObject data, Consumer<JSONObject> done) {
        post(path, data, done, null);
    }

    // The topic reader has its own revision. Opening a sheet must not lose an
    // in-flight page, or route an unrelated page error into a form.
    void post(String path, JSONObject data, Consumer<JSONObject> done, Consumer<Api.ApiException> pageError) {
        if (!host.sameSession()) return;
        int token = generation;
        new Thread(() -> {
            try {
                JSONObject result = host.api().post(path, data);
                host.runOnUiThread(() -> {
                    if (!host.sameSession()) return;
                    if (pageError != null || token == generation) done.accept(result);
                    else if ("delete".equals(data.optString("action"))) host.refresh();
                });
            } catch (Api.ApiException e) {
                host.runOnUiThread(() -> {
                    if (!host.sameSession()) return;
                    if (e.code == 401) { host.relaunchLogin(); return; }
                    if (pageError != null) { pageError.accept(e); return; }
                    if (token != generation) return;
                    busy = false;
                    if (dialog == null) Ui.toast(host, e.getMessage());
                    else {
                        error.setText(e.getMessage());
                        if (e.code == 409) refresh();
                    }
                });
            }
        }, "panel-workspace").start();
    }

    private LinearLayout column() {
        LinearLayout view = new LinearLayout(host);
        view.setOrientation(LinearLayout.VERTICAL);
        int pad = Ui.dp(host, 12);
        view.setPadding(pad, 0, pad, 0);
        return view;
    }

    private Button button(LinearLayout box, String name, Runnable run) {
        Button b = Ui.button(host, name, "tiny");
        b.setOnClickListener(v -> run.run());
        box.addView(b, -1, -2);
        return b;
    }

    private void prompt(String label, String initial, Consumer<String> receive) {
        EditText value = new EditText(host);
        value.setText(initial);
        value.setMaxLines(5);
        value.setSaveEnabled(false);
        editor = new AlertDialog.Builder(host).setTitle(label).setView(value)
            .setPositiveButton("Сохранить", (d,w) -> {
                String s = value.getText().toString().trim();
                if (!s.isEmpty()) receive.accept(s);
            }).setNegativeButton("Отмена", null).show();
    }

    void confirm(String question, Runnable accepted) {
        int token = generation;
        editor = new AlertDialog.Builder(host).setMessage(question)
                .setPositiveButton("Подтвердить", (d, w) -> {
                    if (token == generation && host.sameSession()) accepted.run();
                }).setNegativeButton("Отмена", null).show();
    }

    private void close() { if (dialog != null) dialog.dismiss(); }

    void open(boolean board, String text) {
        close();
        ++generation;
        busy = attention = false;
        tasks = board;
        LinearLayout shell = column();
        shell.addView(Ui.section(host, tasks ? "Поручения" : "Темы и решения"));
        shell.setBackgroundColor(host.getColor(R.color.surface));
        scroll = new ScrollView(host);
        LinearLayout content = column();
        scroll.addView(content);
        shell.addView(scroll, new LinearLayout.LayoutParams(-1, 0, 1));
        field = new EditText(host);
        field.setHint(tasks ? "Текст поручения" : "Темы, решения, заметки");
        field.setSaveEnabled(false);
        field.setMaxLines(4);
        field.setText(tasks ? (text.isEmpty() ? draft : text) : "");
        content.addView(field);
        error = Ui.text(host, "", true, false);
        error.setMinLines(1);
        content.addView(error);
        if (tasks) {
            button(content, "Показать шаги", () -> {
                String s = field.getText().toString().trim();
                if (!s.isEmpty()) run(json("action","preview","text",s), out -> field.setText(""));
            });
            content.addView(Ui.text(host,"До подтверждения черновик виден только тебе. Отмена остатка не останавливает уже начатую уборку.",true,false));
            android.widget.CheckBox check = new android.widget.CheckBox(host);
            check.setText("Требует внимания");
            check.setOnCheckedChangeListener((v,on) -> { attention = on; refresh(); });
            content.addView(check);
        } else {
            button(content, "Найти", this::refresh);
            if (!chat.privateMode) button(content, "Новая тема", () -> prompt("Название темы. Хранится до удаления.", "",
                    s -> run(json("action","create","title",s), out -> choose(out.optLong("topic"),s,0))));
            button(content, "Быстрый чат", () -> choose(0,"Быстрый чат",0));
            button(content, "Временный чат", () -> choose(-1,"Временный чат",0));
            content.addView(Ui.text(host,"Временный чат не сохраняется. Текст может обрабатывать внешняя модель.",true,false));
        }
        body = column();
        content.addView(body);
        AdaptiveRow footer = new AdaptiveRow(host);
        Button refresh = Ui.button(host,"Обновить","tiny");
        refresh.setOnClickListener(v -> refresh());
        footer.addView(refresh, new LinearLayout.LayoutParams(0, -2, 1));
        Button dismiss = Ui.button(host,"Закрыть","tiny");
        dismiss.setOnClickListener(v -> close());
        footer.addView(dismiss, new LinearLayout.LayoutParams(0, -2, 1));
        shell.addView(footer);
        dialog = new android.app.Dialog(host);
        dialog.requestWindowFeature(android.view.Window.FEATURE_NO_TITLE);
        dialog.setContentView(shell);
        dialog.setOnDismissListener(d -> {
            if (d != dialog) return;
            if (tasks) draft = field.getText().toString();
            dialog = null;
        });
        dialog.show();
        dialog.getWindow().setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        dialog.getWindow().setLayout(-1, -1);
        refresh();
    }

    private void choose(long id, String title, long anchor) {
        if (chat.switchTopic(id,title,anchor)) close();
    }

    private void run(JSONObject data, Consumer<JSONObject> done) {
        if (busy) return;
        busy = true;
        error.setText("");
        post(tasks ? "/tasks" : "/chat", data, out -> {
            busy = false;
            if (dialog == null && !"delete".equals(data.optString("action"))) return;
            if (done != null) done.accept(out);
            if (dialog != null && dialog.isShowing()) refresh();
        });
    }

    private static void each(JSONArray list, Consumer<JSONObject> callback) {
        if (list == null) return;
        for (int i=0; i<list.length(); i++) {
            JSONObject item = list.optJSONObject(i);
            if (item != null) callback.accept(item);
        }
    }

    private static String date(JSONObject obj) {
        return DateFormat.getDateTimeInstance(DateFormat.MEDIUM,DateFormat.SHORT)
                .format(new Date((long)(obj.optDouble("created",0)*1000)));
    }

    private void refresh() {
        if (busy) return;
        busy = true;
        String q = field.getText().toString().trim();
        boolean search = !tasks && !q.isEmpty();
        post(tasks ? "/tasks" : "/chat", json("action", search ? "search":"list","query",search ? q:""), out -> {
            busy = false;
            if (dialog == null) return;
            error.setText("");
            int y = scroll.getScrollY();
            body.removeAllViews();
            if (tasks) {
                each(out.optJSONArray("cards"), this::card);
                each(out.optJSONArray("templates"), t -> {
                    heading("Шаблон · " + t.optString("name"));
                    button(body,"В черновик", () -> run(json("action","use","id",t.optLong("id")),null));
                    button(body,"Без покупок", () -> run(json("action","use","id",t.optLong("id"),"skip_shopping",true),null));
                    button(body,"Удалить шаблон", () -> confirm("Удалить общий шаблон?",
                            () -> run(json("action","delete_template","id",t.optLong("id")),null)));
                });
            } else if (search) {
                each(out.optJSONArray("results"), item -> {
                    heading(item.optString("title"));
                    body.addView(Ui.text(host,item.optString("body"),true,false));
                    source(item);
                    button(body,"Действия", () -> message(item.optString("body",item.optString("title")),0));
                });
                if (body.getChildCount()==0) heading("Совпадений нет");
            } else {
                each(out.optJSONArray("topics"), this::topic);
                heading("Личные решения");
                each(out.optJSONArray("decisions"), this::decision);
            }
            scroll.post(() -> scroll.scrollTo(0,y));
        });
    }

    private void heading(String s) { body.addView(Ui.section(host,s)); }

    private void card(JSONObject c) {
        String status = c.optString("status");
        if (attention && !"Требует внимания".equals(status)) return;
        heading(c.optString("label")+" · "+status);
        JSONArray lines = c.optJSONArray("lines");
        StringBuilder details = new StringBuilder(c.optString("summary"));
        if (lines != null) for (int i=0;i<lines.length();i++) details.append("\n").append(lines.optString(i));
        body.addView(Ui.text(host,details.toString(),false,false));
        each(c.optJSONArray("actions"), a -> {
            String label = a.optString("label");
            button(body,label, () -> {
                Consumer<String> submit = value -> {
                    Runnable apply = () -> run(json("id",c.optLong("id"),"rev",c.opt("rev"),"kind",c.optString("kind"),
                            "action",a.optString("action"),"step",a.optLong("step"),"value",value),null);
                    if (a.optBoolean("confirm")) confirm(label+" "+value+"?\n"+details+
                            ("draft".equals(c.optString("kind")) ? "\nШаги станут общими." : ""),apply);
                    else apply.run();
                };
                if (a.optString("field").isEmpty()) submit.accept("");
                else prompt(a.optString("field"),"",submit);
            });
        });
    }

    private void topic(JSONObject t) {
        long id = t.optLong("id");
        String title = t.optString("title");
        boolean archived = t.optInt("archived") != 0;
        button(body,(archived ? "Архив · " : "")+(t.optInt("pinned")!=0 ? "★ " : "")+title, () -> {
            String[] options = {"Открыть","Переименовать",t.optInt("pinned")!=0 ? "Открепить":"Закрепить",
                    archived ? "Вернуть":"В архив","Удалить"};
            editor = new AlertDialog.Builder(host).setTitle(title).setItems(options,(d,w) -> {
                if (w==0) { choose(id,title,0); return; }
                String op = new String[]{"","rename","pin","archive","delete"}[w];
                Consumer<String> apply = value -> run(json("action",op,"topic",id,"rev",t.optInt("rev"),"title",value),
                        out -> chat.topicChanged(id,op,value));
                if (w==1) prompt("Название темы",title,apply);
                else if (w==4) confirm("Удалить все сообщения темы? Решения сохранятся.",()->apply.accept(""));
                else apply.accept("");
            }).show();
        });
    }

    private void source(JSONObject item) {
        if (item.optLong("message")>0) button(body,"Открыть источник",
                () -> choose(item.optLong("topic"),"Источник",item.optLong("message")));
        else if (item.has("message")) body.addView(Ui.text(host,"Без источника",true,false));
    }

    private void decision(JSONObject item) {
        long id = item.optLong("id");
        heading(date(item));
        body.addView(Ui.text(host,item.optString("text"),false,false));
        source(item);
        button(body,"Исправить",()->prompt("Новое решение",item.optString("text"),s ->
                run(json("action","revise","id",id,"text",s),null)));
        button(body,"Редакции",()->post("/chat",json("action","versions","id",id),out -> {
            StringBuilder history = new StringBuilder();
            each(out.optJSONArray("versions"),v->history.append(date(v)).append(" · ").append(v.optString("text")).append("\n"));
            editor = new AlertDialog.Builder(host).setMessage(history.toString()).setNegativeButton("Закрыть",null).show();
        }));
        button(body,"Забыть",()->confirm("Удалить все редакции?",()->run(json("action","forget","id",id),null)));
    }

    void message(String text, long id) {
        editor = new AlertDialog.Builder(host).setItems(new String[]{"Копировать","Ответить","Запомнить решение","В общие заметки",
                "В память дома","Сделать поручением"},(d,w) -> {
            if (w==0) host.getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("Чат",text));
            else if (w==1) { close(); chat.reply(text); }
            else if (w==5) open(true,text);
            else prompt(w==2 ? "Личное решение до удаления" : "Точный текст для всех домашних",text,s ->
                    post("/chat",json("action",w==2?"remember":w==3?"note":"share","text",s,"message",id,
                            "topic",id==0?0:Math.max(0,chat.topic),"confirm",w>2),out -> Ui.toast(host,"Сохранено")));
        }).show();
    }
}
