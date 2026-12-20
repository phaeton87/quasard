"""Apply the 4.0 privacy controls to the pinned 3.47 settings screen in the build tree."""
import sys
from pathlib import Path


def overlay(path, *edits):
    text = path.read_text()
    for original, replacement in edits:
        if text.count(original) != 1:
            raise ValueError(f"Unexpected {path.name} layout")
        text = text.replace(original, replacement)
    path.write_text(text)


def apply(root):
    overlay(root / "res/layout/activity_settings.xml",
            ('<RadioGroup android:id="@+id/verbosity"', '''<CheckBox android:id="@+id/stationPrivacy" style="@style/SceneCheck"
                        android:visibility="gone" android:text="Не сохранять голосовые разговоры дома" />
                    <RadioGroup android:id="@+id/verbosity"'''))
    overlay(root / "src/ru/kolonka/panel/SettingsActivity.java",
            ('private CheckBox privateBox;', '''private CheckBox privateBox, stationPrivacy;
    private boolean workspace;'''),
            ('privateBox = findViewById(R.id.setPrivate);', '''privateBox = findViewById(R.id.setPrivate);
        stationPrivacy = findViewById(R.id.stationPrivacy);'''),
            ('render(data.optJSONObject("settings"));', '''JSONObject settings = data.optJSONObject("settings");
                    workspace = settings != null && settings.optInt("workspace") == 4;
                    if (workspace) privateBox.setText("Не сохранять мои чаты");
                    stationPrivacy.setVisibility(workspace && !settings.isNull("station_private") && "admin".equals(data.optString("role")) ? View.VISIBLE : View.GONE);
                    render(settings);'''),
            ('+ privateBox.isChecked() + "/"', '+ privateBox.isChecked() + "/" + stationPrivacy.isChecked() + "/"'),
            ('privateBox.setChecked(s.optBoolean("private", false));', '''privateBox.setChecked(s.optBoolean("chat_private",s.optBoolean("private", false)));
        stationPrivacy.setChecked(s.optBoolean("station_private"));'''),
            ('body.put("private", privateBox.isChecked());', '''// A different client can change privacy while this screen is open.
            // Never send an unchanged switch with an unrelated setting.
            String[] loaded = toggleBaseline.split("/", -1);
            if (!workspace) body.put("private", privateBox.isChecked());
            else if (loaded.length >= 3) {
                if (!loaded[1].equals(String.valueOf(privateBox.isChecked())))
                    body.put("chat_private", privateBox.isChecked());
                if (stationPrivacy.getVisibility()==View.VISIBLE
                        && !loaded[2].equals(String.valueOf(stationPrivacy.isChecked())))
                    body.put("station_private",stationPrivacy.isChecked());
            }'''),
            ('private boolean restoreToggles;', '''private boolean restoreToggles;
    private String settingsSession;'''),
            ('setContentView(R.layout.activity_settings);', '''setContentView(R.layout.activity_settings);
        settingsSession = Prefs.token(this);'''),
            ('new Api(Prefs.url(this), Prefs.token(this)).post(path, body);',
             '''if (!settingsSession.equals(Prefs.token(this))) return;
                new Api(Prefs.url(this), settingsSession).post(path, body);'''),
            ('private void fail(Api.ApiException e) {', '''private void fail(Api.ApiException e) {
        if (isFinishing() || isDestroyed() || !settingsSession.equals(Prefs.token(this))) return;'''))
    overlay(root / "src/ru/kolonka/panel/Prefs.java",
            ('get(c).edit().remove(KEY_TOKEN).apply();',
             'get(c).edit().remove(KEY_TOKEN).remove(KEY_SAY_OUT).apply();'))


if __name__ == "__main__":
    apply(Path(sys.argv[1]))
