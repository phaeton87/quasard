package ru.kolonka.panel;

import org.json.JSONObject;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.URLConnection;
import java.net.URLStreamHandler;
import java.nio.charset.StandardCharsets;

/** Runs in a disposable app_process on an emulator, without a real account or network. */
public final class ChatStreamTest {
    static final String FIRST = "\n \r\n{\"type\":\"delta\",\"text\":\"Мы 🌍\",\"source\":\"DeepSeek Flash\"}\n";
    static final String NEXT = "{\"type\":\"delta\",\"text\":\" здесь\\n\"}\n";
    static final String DONE = "{\"type\":\"done\",\"ok\":true,\"answer\":\"Мы 🌍 здесь\"}\n";
    static final String JSON = "{\"ok\":true,\"answer\":\"Готово\"}";
    static final StringBuilder partial = new StringBuilder();
    static Reply response;
    static String body;
    static int calls;

    static final class Reply extends HttpURLConnection {
        final ByteArrayOutputStream sent = new ByteArrayOutputStream();
        Reply(URL url) { super(url); }
        @Override public void disconnect() {}
        @Override public void connect() {}
        @Override public boolean usingProxy() { return false; }
        @Override public int getResponseCode() { return 200; }
        @Override public String getContentType() {
            return body.equals(JSON) ? "application/json" : "application/x-ndjson; charset=utf-8";
        }
        @Override public OutputStream getOutputStream() { return sent; }
        @Override public InputStream getInputStream() {
            return new ByteArrayInputStream(body.getBytes(StandardCharsets.UTF_8)) {
                // Simulate a socket with no more bytes ready until the next frame arrives.
                @Override public synchronized int available() { return 0; }
                @Override public synchronized int read(byte[] b, int offset, int size) {
                    // Split multibyte characters. The first event must be delivered before EOF.
                    if (pos == FIRST.getBytes(StandardCharsets.UTF_8).length && body.startsWith(FIRST))
                        check(partial.toString().equals("Мы 🌍"));
                    return super.read(b, offset, Math.min(1, size));
                }
            };
        }
        JSONObject payload() throws Exception { return new JSONObject(sent.toString("UTF-8")); }
    }

    static void check(boolean condition) {
        if (!condition) throw new AssertionError();
    }

    static JSONObject read(Api api, String input, String effort) throws Exception {
        partial.setLength(0);
        body = input;
        Api.ChatRequest request = new Api.ChatRequest(event -> partial.append(event.optString("text")));
        return api.ask("Вопрос", false, effort, request);
    }

    public static void main(String[] args) {
        try {
            run();
        } catch (Throwable failure) {
            failure.printStackTrace(System.out);
            System.exit(1);
        }
    }

    static void run() throws Exception {
        URL.setURLStreamHandlerFactory(protocol -> "mock".equals(protocol) ? new URLStreamHandler() {
            @Override protected URLConnection openConnection(URL url) {
                calls++;
                if (url.getPath().endsWith("/chat"))
                    body = FIRST.replace("{","{\"seq\":1,") + NEXT.replace("{","{\"seq\":2,") + DONE;
                return response = new Reply(url);
            }
        } : null);
        Api api = new Api("mock://panel/assistant", "");
        for (String level : new String[]{"none", "low", "high", "max"}) {
            body = JSON;
            api.saveEffort(level);
            check(response.getURL().getPath().endsWith("/settings"));
            check(response.payload().getString("chat_reasoning").equals(level));
            JSONObject result = read(api, FIRST + NEXT + DONE, level);
            check(response.getURL().getPath().endsWith("/ask"));
            check(partial.toString().equals("Мы 🌍 здесь\n"));
            check(result.getString("answer").equals("Мы 🌍 здесь"));
            JSONObject payload = response.payload();
            check(payload.getBoolean("stream") && !payload.getBoolean("say_out"));
            check(payload.getString("reasoning_effort").equals(level));
        }
        check(read(api, JSON, null).getString("answer").equals("Готово"));
        check(!response.payload().has("reasoning_effort") && partial.length() == 0);
        for (String tail : new String[]{"", "{", "{\"type\":\"error\"}",
                "{\"type\":\"done\",\"ok\":false,\"incomplete\":true}"}) {
            int start = calls;
            try {
                read(api, FIRST + tail, "low");
                throw new AssertionError("Truncated stream accepted");
            } catch (Api.ApiException expected) {
                check(calls == start + 1 && partial.toString().equals("Мы 🌍"));
            }
        }
        body = FIRST.replace("{","{\"seq\":1,");
        partial.setLength(0);
        int previous = calls;
        Api.ChatRequest resume = new Api.ChatRequest(event -> partial.append(event.optString("text")));
        String rid = "unique-request-123";
        JSONObject options = new JSONObject().put("request_id",rid).put("topic",4);
        api.ask("Переподключение",false,"high",resume,options);
        check(calls == previous+2 && response.getURL().getPath().endsWith("/chat"));
        check("resume".equals(response.payload().getString("action")) && response.payload().getInt("after")==1);
        check(rid.equals(response.payload().getString("request_id")) && partial.toString().equals("Мы 🌍 здесь\n"));
        check(!options.has("text") && !options.has("reasoning_effort"));
        previous = calls;
        partial.setLength(0);
        body = FIRST.replace("{","{\"seq\":1,") + NEXT.replace("{","{\"seq\":3,") + DONE;
        api.ask("Потеря кадра",false,null,
                new Api.ChatRequest(e -> partial.append(e.optString("text"))), options);
        check(calls == previous+2 && response.payload().getInt("after")==1);
        check(partial.toString().equals("Мы 🌍 здесь\n"));
        previous = calls;
        partial.setLength(0);
        body = FIRST + NEXT + DONE;
        final Api.ChatRequest[] stopping = new Api.ChatRequest[1];
        stopping[0] = new Api.ChatRequest(e -> {
            partial.append(e.optString("text"));
            stopping[0].cancel();
        });
        try {
            api.ask("Остановить", false, null, stopping[0], options);
            throw new AssertionError("Late reply accepted after stop");
        } catch (Api.ApiException expected) {
            check(calls == previous+1 && partial.toString().equals("Мы 🌍"));
        }
        Api.ChatRequest cancelled = new Api.ChatRequest(event -> { throw new AssertionError(); });
        cancelled.cancel();
        try {
            api.ask("Отмена", false, null, cancelled);
            throw new AssertionError("Cancelled request submitted");
        } catch (Api.ApiException expected) {
            check(response.sent.size() == 0);
        }
        System.out.println("PASS Android chat stream, settings, UTF-8, JSON, interruption and cancellation");
    }
}
