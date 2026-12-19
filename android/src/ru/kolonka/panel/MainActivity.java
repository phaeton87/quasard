package ru.kolonka.panel;

import android.content.Intent;
import android.os.Bundle;
import android.view.View;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import org.json.JSONObject;

import java.lang.ref.WeakReference;

public class MainActivity extends PanelActivity {

    // При смене конфигурации продолжаем уже отправленный POST. В Bundle для
    // восстановления после остановки процесса идут только поля, без запроса и ссылок.
    static final class Drafts {
        final Bundle values = new Bundle();
        WeakReference<TabItems> items;
        WeakReference<TabTimers> timers;
        boolean itemBusy, jobBusy;

        // При любом вводе форма создаёт новый снимок, даже если вернули прежний текст.
        boolean clearSent(String kind, Bundle sent) {
            if (sent == null || values.getBundle(kind) != sent) return false;
            values.remove(kind);
            return true;
        }
    }

    Drafts drafts;
    private Api api;
    private String sessionToken;

    boolean sameSession() {
        return !isFinishing() && !isDestroyed() && sessionToken != null
                && !sessionToken.isEmpty() && sessionToken.equals(Prefs.token(this));
    }
    private TabChat chatTab;
    private TabItems itemsTab;
    private TabTimers timersTab;
    private TodayCard todayCard;
    private View homeView;
    private LinearLayout navHome;
    private static final int HOME = 4;
    private int currentTab = HOME;
    private View chatView;
    private View itemsView;
    private View timersView;
    private View moreView;
    private LinearLayout navChat;
    private LinearLayout navItems;
    private LinearLayout navTimers;
    private LinearLayout navMore;
    private TextView subtitle;
    private View loadError;
    private TextView loadErrorText;
    volatile boolean dataFailed = false;

    Api api() {
        return api;
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Prefs.applyNightMode(this);
        setContentView(R.layout.activity_main);
        sessionToken = Prefs.token(this);
        api = new Api(Prefs.url(this), sessionToken);
        loadError = findViewById(R.id.loadError);
        loadErrorText = findViewById(R.id.loadErrorText);
        loadErrorText.setOnClickListener(v -> new android.app.AlertDialog.Builder(this)
                .setMessage(loadErrorText.getText()).setPositiveButton("Закрыть", null).show());
        findViewById(R.id.loadErrorRetry).setOnClickListener(v -> refresh());

        FrameLayout content = findViewById(R.id.content);
        homeView = getLayoutInflater().inflate(R.layout.layout_home, content, false);
        content.addView(homeView);
        adjustHomeArt(getResources().getConfiguration());
        chatView = getLayoutInflater().inflate(R.layout.layout_chat, content, false);
        itemsView = getLayoutInflater().inflate(R.layout.layout_items, content, false);
        timersView = getLayoutInflater().inflate(R.layout.layout_timers, content, false);
        moreView = getLayoutInflater().inflate(R.layout.layout_more, content, false);
        content.addView(chatView);
        content.addView(itemsView);
        content.addView(timersView);
        content.addView(moreView);
        subtitle = homeView.findViewById(R.id.subtitle);
        ((TextView) moreView.findViewById(R.id.versionBadge)).setText("Версия " + UpdateManager.installedName(this));

        chatTab = new TabChat(this);
        chatTab.bind(chatView);
        drafts = (Drafts) getLastNonConfigurationInstance();
        if (drafts == null) {
            drafts = new Drafts();
            if (savedInstanceState != null && savedInstanceState.containsKey("formDrafts"))
                drafts.values.putAll(savedInstanceState.getBundle("formDrafts"));
        }
        itemsTab = new TabItems(this);
        drafts.items = new WeakReference<>(itemsTab);
        itemsTab.bind(itemsView);
        timersTab = new TabTimers(this);
        drafts.timers = new WeakReference<>(timersTab);
        timersTab.bind(timersView);
        if (savedInstanceState != null) timersTab.restoreState(savedInstanceState);
        todayCard = new TodayCard(this);
        todayCard.bind(homeView);
        navHome = findViewById(R.id.navHome);
        navHome.setOnClickListener(v -> showTab(HOME));
        homeView.findViewById(R.id.homeAsk).setOnClickListener(v -> {
            showTab(0);
            chatView.findViewById(R.id.chatInput).requestFocus();
        });
        homeView.findViewById(R.id.homeScenarios).setOnClickListener(v -> openSettings("scenarios"));
        homeView.findViewById(R.id.homeNotes).setOnClickListener(v -> {
            itemsTab.openNotes();
            showTab(1);
        });
        homeView.findViewById(R.id.homeTimers).setOnClickListener(v -> showTab(2));

        navChat = findViewById(R.id.navChat);
        navItems = findViewById(R.id.navItems);
        navTimers = findViewById(R.id.navTimers);
        navMore = findViewById(R.id.navMore);
        navChat.setOnClickListener(v -> showTab(0));
        navItems.setOnClickListener(v -> showTab(1));
        navTimers.setOnClickListener(v -> showTab(2));
        navMore.setOnClickListener(v -> showTab(3));

        findViewById(R.id.menuPlans).setOnClickListener(v -> {
            if (!chatTab.openTasks()) startActivity(new Intent(this, PlansActivity.class));
        });
        findViewById(R.id.menuMemory).setOnClickListener(v -> startActivity(new Intent(this, MemoryActivity.class)));
        findViewById(R.id.menuHistory).setOnClickListener(v -> startActivity(new Intent(this, HistoryActivity.class)));
        findViewById(R.id.menuSettings).setOnClickListener(v -> openSettings("settings"));
        findViewById(R.id.menuScenarios).setOnClickListener(v -> openSettings("scenarios"));
        findViewById(R.id.menuProfile).setOnClickListener(v -> openSettings("profile"));
        findViewById(R.id.menuUsers).setOnClickListener(v -> openSettings("users"));
        findViewById(R.id.menuCalendar).setOnClickListener(v -> openSettings("calendar"));
        findViewById(R.id.menuJournal).setOnClickListener(v -> startActivity(new Intent(this, JournalActivity.class)));
        findViewById(R.id.menuDiag).setOnClickListener(v -> startActivity(new Intent(this, DiagnosticsActivity.class)));
        findViewById(R.id.menuHelp).setOnClickListener(v -> startActivityForResult(new Intent(this, HelpActivity.class), HELP_SNIPPET_REQUEST));
        findViewById(R.id.menuAbout).setOnClickListener(v -> startActivity(new Intent(this, AboutActivity.class)));

        if (savedInstanceState != null) itemsTab.restoreCategory(savedInstanceState.getString("itemKind"),
                savedInstanceState.getString("noteQuery"));
        showTab(savedInstanceState == null ? HOME : savedInstanceState.getInt("currentTab", HOME));
        UpdateManager.checkQuiet(this, api);
    }

    @Override
    protected void onResume() {
        super.onResume();
        UpdateManager.retryInstall(this);
        if (itemsTab == null || isFinishing()) return;
        if (!sameSession()) { relaunchLogin(); return; }
        foreground = true;
        refresh();
        homeView.postDelayed(sync, 12000);
    }

    @Override protected void onPause() {
        foreground = false;
        ++generation;
        reading = false;
        if (chatTab != null) chatTab.pause();
        if (homeView != null) homeView.removeCallbacks(sync);
        super.onPause();
    }

    private boolean foreground;
    private int generation;
    private boolean reading;
    private final Runnable sync = new Runnable() {
        @Override public void run() {
            if (!foreground) return;
            syncVisible();
            homeView.postDelayed(this, 12000);
        }
    };

    private void syncVisible() {
        if (currentTab == HOME) todayCard.loadQuietly();
        if ((currentTab == 0 || currentTab == 1 || currentTab == 2) && !reading
                && !drafts.itemBusy && !drafts.jobBusy && !itemsTab.writing()) loadData(true);
    }

    private void openSettings(String section) {
        Intent i = new Intent(this, SettingsActivity.class);
        i.putExtra(SettingsActivity.EXTRA_SECTION, section);
        startActivity(i);
    }

    @Override
    public Object onRetainNonConfigurationInstance() {
        return drafts;
    }

    @Override
    protected void onSaveInstanceState(Bundle outState) {
        outState.putBundle("formDrafts", new Bundle(drafts.values));
        outState.putInt("currentTab", currentTab);
        if (timersTab != null) timersTab.saveState(outState);
        if (itemsTab != null) {
            outState.putString("itemKind", itemsTab.activeKind());
            outState.putString("noteQuery", itemsTab.noteQuery());
        }
        super.onSaveInstanceState(outState);
    }

    @Override
    public void onBackPressed() {
        if (currentTab != HOME) showTab(HOME);
        else super.onBackPressed();
    }

    private static final int HELP_SNIPPET_REQUEST = 170;

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != HELP_SNIPPET_REQUEST || resultCode != RESULT_OK || data == null || chatTab == null) return;
        String phrase = data.getStringExtra(HelpActivity.EXTRA_HELP_SNIPPET);
        if (phrase == null || phrase.trim().isEmpty() || phrase.length() > 1000) return;
        showTab(0);
        if (!chatTab.prefillFromHelp(phrase)) Ui.toast(this, "Черновик не заменён");
    }

    void restoreChatVisibility() {
        chatView.setVisibility(currentTab == 0 ? View.VISIBLE : View.GONE);
    }

    private void showTab(int index) {
        currentTab = index;
        homeView.setVisibility(index == HOME ? View.VISIBLE : View.GONE);
        tint(navHome, index == HOME);
        chatView.setVisibility(index == 0 && !chatTab.suspended() ? View.VISIBLE : View.GONE);
        if (index == 0 && chatTab != null) chatTab.onShown();
        itemsView.setVisibility(index == 1 ? View.VISIBLE : View.GONE);
        timersView.setVisibility(index == 2 ? View.VISIBLE : View.GONE);
        moreView.setVisibility(index == 3 ? View.VISIBLE : View.GONE);
        tint(navChat, index == 0);
        tint(navItems, index == 1);
        tint(navTimers, index == 2);
        tint(navMore, index == 3);
        if (foreground) syncVisible();
    }

    private void adjustHomeArt(android.content.res.Configuration config) {
        boolean compact = config.screenHeightDp < 640 && config.fontScale >= 1.3f;
        homeView.findViewById(R.id.homeArt).setVisibility(compact ? View.GONE : View.VISIBLE);
    }

    @Override public void onConfigurationChanged(android.content.res.Configuration config) {
        super.onConfigurationChanged(config);
        adjustHomeArt(config);
    }

    private void tint(LinearLayout nav, boolean active) {
        nav.setSelected(active);
        if (android.os.Build.VERSION.SDK_INT >= 26) nav.setTooltipText(nav.getContentDescription());
        int color = getColor(active ? R.color.homeSignal : R.color.textFaint);
        ((ImageView) nav.getChildAt(0)).setColorFilter(color);
        ((TextView) nav.getChildAt(1)).setTextColor(color);
    }

    void refresh() {
        if (!foreground || !sameSession()) return;
        todayCard.loadQuietly();
        loadData(false);
    }

    private void loadData(boolean background) {
        final int request = ++generation;
        final int effortRevision = chatTab.effortRevision();
        final int topicRevision = chatTab.topicRevision();
        reading = true;
        new Thread(() -> {
            try {
                JSONObject data = api.get("/data");
                runOnUiThread(() -> {
                    if (request != generation || !sameSession()) return;
                    reading = false;
                    if (background && (drafts.itemBusy || drafts.jobBusy || itemsTab.writing())) return;
                    dataFailed = false;
                    loadError.setVisibility(View.GONE);
                    String place = data.isNull("location") ? "" : data.optString("location").trim();
                    String zone = data.isNull("timezone") ? "" : data.optString("timezone").trim();
                    subtitle.setText(place + (place.isEmpty() || zone.isEmpty() ? "" : " · ") + zone);
                    subtitle.setVisibility(subtitle.length() > 0 ? View.VISIBLE : View.GONE);
                    findViewById(R.id.menuUsers).setVisibility(
                            "admin".equals(data.optString("role")) ? View.VISIBLE : View.GONE);
                    itemsTab.render(data);
                    timersTab.render(data);
                    chatTab.seed(data, effortRevision, topicRevision);
                });
            } catch (Api.ApiException e) {
                runOnUiThread(() -> {
                    if (request != generation || !sameSession()) return;
                    reading = false;
                    if (!background || !dataFailed || e.code == 401) onApiError(e);
                });
            }
        }).start();
    }

    void onApiError(Api.ApiException e) {
        if (e.code == 401) {
            relaunchLogin();
            return;
        }
        // Сбой загрузки не должен исчезать тостом: блок с повтором живёт, пока сервер не ответит.
        dataFailed = true;
        runOnUiThread(() -> {
            itemsTab.showLoadFailed();
            timersTab.showLoadFailed();
            loadErrorText.setText("Не удалось загрузить данные: " + e.getMessage());
            loadError.setVisibility(View.VISIBLE);
        });
    }

    void relaunchLogin() {
        if (isFinishing() || isDestroyed()) return;
        ++generation;
        if (chatTab != null) chatTab.shutdown();
        if (sameSession()) Prefs.clearToken(this);
        Intent i = new Intent(this, LoginActivity.class);
        i.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK);
        startActivity(i);
        finish();
    }

    @Override
    protected void onDestroy() {
        chatTab.shutdown();
        super.onDestroy();
    }
}
