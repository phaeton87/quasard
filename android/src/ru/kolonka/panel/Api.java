package ru.kolonka.panel;

import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.ByteArrayOutputStream;
import java.io.InputStreamReader;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.Locale;

/** HTTP-клиент панели: тот же API, что у веб-панели (/assistant/*). */
public class Api {

    public static class ApiException extends Exception {
        public final int code;

        public ApiException(int code, String message) {
            super(message);
            this.code = code;
        }
    }

    private final String base;
    private String token;

    public Api(String base, String token) {
        this.base = base.endsWith("/") ? base.substring(0, base.length() - 1) : base;
        this.token = token == null ? "" : token;
    }

    public String getBase() {
        return base;
    }

    public void setToken(String token) {
        this.token = token == null ? "" : token;
    }

    /** Вход: POST /login {username,password} → токен из Set-Cookie. */
    public String login(String username, String password) throws ApiException {
        HttpURLConnection con = null;
        try {
            con = (HttpURLConnection) new URL(base + "/login").openConnection();
            con.setRequestMethod("POST");
            con.setConnectTimeout(10000);
            con.setReadTimeout(15000);
            con.setRequestProperty("Content-Type", "application/json");
            con.setDoOutput(true);
            JSONObject body = new JSONObject();
            body.put("username", username);
            body.put("password", password);
            try (OutputStream os = con.getOutputStream()) {
                os.write(body.toString().getBytes(StandardCharsets.UTF_8));
            }
            int status = con.getResponseCode();
            String setCookie = con.getHeaderField("Set-Cookie");
            if (status != 200) {
                throw new ApiException(status, errorOf(status, read(con.getErrorStream())));
            }
            if (setCookie != null) {
                for (String part : setCookie.split(";")) {
                    String p = part.trim();
                    if (p.startsWith("assistant_session=")) {
                        token = p.substring("assistant_session=".length());
                        return token;
                    }
                }
            }
            throw new ApiException(500, "Сервер не выдал сеанс");
        } catch (ApiException e) {
            throw e;
        } catch (Exception e) {
            throw new ApiException(0, "Сервер недоступен: " + e.getMessage());
        } finally {
            if (con != null) con.disconnect();
        }
    }

    public JSONObject get(String path) throws ApiException {
        return request("GET", path, null, 20000);
    }

    public JSONObject post(String path, JSONObject body) throws ApiException {
        return request("POST", path, body, 20000);
    }

    public void saveEffort(String level) throws ApiException {
        JSONObject body = new JSONObject();
        try {
            body.put("chat_reasoning", level);
        } catch (org.json.JSONException e) {
            throw new ApiException(0, "Не удалось подготовить настройку");
        }
        if (!post("/settings", body).optBoolean("ok"))
            throw new ApiException(0, "Уровень не сохранён");
    }

    interface OnDelta {
        void append(JSONObject event);
    }

    /** Один запрос чата. Отмена не затрагивает синхронизацию и следующий вопрос. */
    static final class ChatRequest {
        private final OnDelta sink;
        private volatile HttpURLConnection connection;
        private volatile boolean cancelled;
        private int after;

        ChatRequest(OnDelta sink) { this.sink = sink; }

        void cancel() {
            cancelled = true;
            HttpURLConnection current = connection;
            if (current != null) new Thread(current::disconnect, "chat-stop").start();
        }

        private void checkActive() throws ApiException {
            if (cancelled) throw new ApiException(0, "Ожидание остановлено");
        }

        private JSONObject readEvents(InputStream in) throws Exception {
            try (BufferedReader lines = new BufferedReader(new InputStreamReader(in, StandardCharsets.UTF_8))) {
                String line;
                while ((line = lines.readLine()) != null) {
                    checkActive();
                    if (line.trim().isEmpty()) continue; // Пока Flash думает, приходят пустые строки.
                    JSONObject event = new JSONObject(line);
                    String type = event.optString("type");
                    if ("done".equals(type)) return checked(event);
                    if (!"delta".equals(type) || !(event.opt("text") instanceof String)) break;
                    int seq = event.optInt("seq", 0);
                    if (seq > 0 && seq <= after) continue;
                    if (seq > after + 1) throw new ApiException(0, "Пропущен фрагмент ответа.");
                    if (seq > 0) after = seq;
                    sink.append(event);
                }
            }
            throw new ApiException(0, "Ответ прерван.");
        }

        private JSONObject checked(JSONObject result) throws ApiException {
            checkActive();
            if (!result.optBoolean("ok") || result.optBoolean("incomplete")
                    || !(result.opt("answer") instanceof String))
                throw new ApiException(0, "Ответ прерван.");
            return result;
        }
    }

    JSONObject ask(String text, boolean sayOut, String effort, ChatRequest chat) throws ApiException {
        return ask(text, sayOut, effort, chat, new JSONObject());
    }

    JSONObject ask(String text, boolean sayOut, String effort, ChatRequest chat, JSONObject options) throws ApiException {
        JSONObject body;
        try {
            // Cancellation on the UI thread can still read the request id.
            body = new JSONObject(options.toString());
            body.put("text", text);
            body.put("say_out", sayOut);
            body.put("stream", true);
            if (effort != null) body.put("reasoning_effort", effort);
        } catch (org.json.JSONException e) {
            throw new ApiException(0, "Не удалось подготовить вопрос");
        }
        boolean thinking = effort != null && !"none".equals(effort);
        int timeout = thinking ? 360000 : 120000;
        try {
            return request("POST", "/ask", body, timeout, chat);
        } catch (ApiException failure) {
            if (failure.code != 0 || chat.cancelled || !body.has("request_id") || body.optBoolean("temporary"))
                throw failure;
            JSONObject resume = new JSONObject();
            try {
                resume.put("action", "resume").put("request_id", body.optString("request_id")).put("after", chat.after);
            } catch (org.json.JSONException e) { throw failure; }
            return request("POST", "/chat", resume, timeout, chat);
        }
    }

    private JSONObject request(String method, String path, JSONObject body, int readTimeout) throws ApiException {
        return request(method, path, body, readTimeout, null);
    }

    private JSONObject request(String method, String path, JSONObject body, int readTimeout,
                               ChatRequest chat) throws ApiException {
        HttpURLConnection con = null;
        try {
            con = (HttpURLConnection) new URL(base + path).openConnection();
            con.setRequestMethod(method);
            con.setConnectTimeout(10000);
            con.setReadTimeout(readTimeout);
            if (chat != null) {
                chat.connection = con;
                chat.checkActive();
                con.setInstanceFollowRedirects(false);
                con.setRequestProperty("Accept", "application/x-ndjson, application/json");
                con.setRequestProperty("Accept-Encoding", "identity");
            } else {
                con.setRequestProperty("Accept", "application/json");
            }
            if (token != null && !token.isEmpty()) {
                con.setRequestProperty("Cookie", "assistant_session=" + token);
            }
            if (body != null) {
                con.setRequestProperty("Content-Type", "application/json");
                con.setDoOutput(true);
                byte[] payload = body.toString().getBytes(StandardCharsets.UTF_8);
                if (chat != null) con.setFixedLengthStreamingMode(payload.length);
                try (OutputStream os = con.getOutputStream()) {
                    if (chat != null) chat.checkActive();
                    os.write(payload);
                }
            }
            int status = con.getResponseCode();
            if (status < 200 || status >= 300)
                throw new ApiException(status, errorOf(status, read(con.getErrorStream())));
            if (chat != null) {
                chat.checkActive();
                String type = con.getContentType();
                if (type != null && type.toLowerCase(Locale.ROOT).startsWith("application/x-ndjson"))
                    return chat.readEvents(con.getInputStream());
            }
            String text = read(con.getInputStream());
            JSONObject result = text.isEmpty() ? new JSONObject() : new JSONObject(text);
            return chat != null ? chat.checked(result) : result;
        } catch (ApiException e) {
            throw e;
        } catch (Exception e) {
            throw new ApiException(0, "Сервер недоступен: " + e.getMessage());
        } finally {
            if (chat != null) chat.connection = null;
            if (con != null) con.disconnect();
        }
    }

    private static String errorOf(int status, String body) {
        try {
            String detail = new JSONObject(body).optString("detail", "");
            if (!detail.isEmpty()) return detail;
        } catch (Exception ignored) {
        }
        if (status == 401) return "Неверный логин или пароль.";
        return "Ошибка сервера " + status;
    }

    private static String read(InputStream is) {
        if (is == null) return "";
        try {
            ByteArrayOutputStream buf = new ByteArrayOutputStream();
            byte[] chunk = new byte[8192];
            int n;
            while ((n = is.read(chunk)) > 0) buf.write(chunk, 0, n);
            return new String(buf.toByteArray(), StandardCharsets.UTF_8);
        } catch (Exception e) {
            return "";
        } finally {
            try {
                is.close();
            } catch (Exception ignored) {
            }
        }
    }
}