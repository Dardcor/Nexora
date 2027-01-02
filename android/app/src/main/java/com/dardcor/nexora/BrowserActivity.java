package com.dardcor.nexora;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.DownloadManager;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.graphics.Bitmap;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.text.Editable;
import android.text.TextUtils;
import android.text.TextWatcher;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.webkit.CookieManager;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebStorage;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.BaseAdapter;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.ImageButton;
import android.widget.PopupMenu;
import android.widget.ProgressBar;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;

public final class BrowserActivity extends Activity {
    static { System.loadLibrary("nexora_android"); }
    private static native String dispatch(String directory, String op, String id, String value, String title);
    private static final ExecutorService storage = Executors.newSingleThreadExecutor();
    private static final String[] ENGINES = {"google", "duckduckgo", "bing", "brave"};
    private static final String RELEASE_PAGE = "https://github.com/Dardcor/Nexora/releases";
    private final LinkedHashMap<String, WebView> pages = new LinkedHashMap<>(8, 0.75f, true);
    private final Downloads downloads = new Downloads(this);
    private FrameLayout content;
    private EditText address;
    private View findRow;
    private EditText findQuery;
    private TextView findCount;
    private WebView findTarget;
    private Button counter;
    private ImageButton star;
    private ProgressBar progress;
    private JSONArray tabs = new JSONArray();
    private String active = "", engine = "";
    private WebView page;

    private void send(String op, String id, String value, String title, Consumer<JSONObject> done) {
        storage.execute(() -> {
            try {
                String raw = dispatch(getNoBackupFilesDir().getAbsolutePath(), op, id, value, title == null ? "" : title);
                JSONObject result = new JSONObject(raw);
                runOnUiThread(() -> {
                    if (isFinishing() || isDestroyed()) return;
                    if (result.has("error")) {
                        message("address".equals(result.optString("error")) ? R.string.invalid_address : R.string.error);
                    } else {
                        done.accept(result);
                    }
                });
            } catch (RuntimeException | JSONException error) {
                runOnUiThread(() -> message(R.string.error));
            }
        });
    }

    private void change(String op, String id, String value) {
        send(op, id, value, "", this::render);
    }

    private void message(int text) {
        Toast.makeText(this, text, Toast.LENGTH_SHORT).show();
    }

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        setContentView(R.layout.browser);
        View root = findViewById(R.id.root);
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            root.setOnApplyWindowInsetsListener((v, insets) -> {
                android.graphics.Insets padding = insets.getInsets(WindowInsets.Type.systemBars()
                        | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
                v.setPadding(padding.left, padding.top, padding.right, padding.bottom);
                return WindowInsets.CONSUMED;
            });
            root.requestApplyInsets();
        }
        content = findViewById(R.id.content);
        address = findViewById(R.id.address);
        findRow = findViewById(R.id.find_row);
        findQuery = findViewById(R.id.find_query);
        findCount = findViewById(R.id.find_count);
        findViewById(R.id.find_previous).setOnClickListener(v -> moveFind(false));
        findViewById(R.id.find_next).setOnClickListener(v -> moveFind(true));
        findViewById(R.id.find_done).setOnClickListener(v -> hideFind());
        findQuery.addTextChangedListener(new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence text, int start, int count, int after) {}
            @Override public void onTextChanged(CharSequence text, int start, int before, int count) {
                if (findTarget == null) return;
                findCount.setText("");
                enable(R.id.find_previous, false);
                enable(R.id.find_next, false);
                if (text.length() == 0) findTarget.clearMatches();
                else findTarget.findAllAsync(text.toString());
            }
            @Override public void afterTextChanged(Editable text) {}
        });
        findQuery.setOnEditorActionListener((input, action, key) -> {
            if (action != EditorInfo.IME_ACTION_SEARCH) return false;
            moveFind(true);
            getSystemService(InputMethodManager.class).hideSoftInputFromWindow(findQuery.getWindowToken(), 0);
            return true;
        });
        counter = findViewById(R.id.tabs);
        star = findViewById(R.id.bookmark);
        progress = findViewById(R.id.progress);
        address.setOnEditorActionListener((input, action, key) -> {
            if (action != EditorInfo.IME_ACTION_GO && (key == null || key.getKeyCode() != KeyEvent.KEYCODE_ENTER
                    || key.getAction() != KeyEvent.ACTION_DOWN)) return false;
            String target = input.getText().toString();
            String requestedTab = active;
            send("resolve", active, target, "", result -> {
                if (active.equals(requestedTab)) load(result.optString("url"));
            });
            return true;
        });
        address.setOnFocusChangeListener((field, focused) -> {
            if (!focused) updateControls();
        });
        findViewById(R.id.search).setOnClickListener(v -> {
            address.requestFocus();
            getSystemService(InputMethodManager.class).showSoftInput(address, InputMethodManager.SHOW_IMPLICIT);
        });
        findViewById(R.id.add).setOnClickListener(v -> change("new", "", ""));
        findViewById(R.id.back).setOnClickListener(v -> page.goBack());
        findViewById(R.id.forward).setOnClickListener(v -> page.goForward());
        findViewById(R.id.reload).setOnClickListener(v -> page.reload());
        findViewById(R.id.bookmarks).setOnClickListener(v -> library("bookmarks"));
        findViewById(R.id.history).setOnClickListener(v -> library("history"));
        findViewById(R.id.menu).setOnClickListener(this::menu);
        counter.setOnClickListener(v -> entries("tabs", tabs));
        star.setOnClickListener(v -> toggleBookmark(page.getUrl(), page.getTitle()));
        updateControls();
        change("state", "", "");
        if (state == null) openExternal(getIntent());
    }

    @Override protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        openExternal(intent);
    }

    static boolean isWeb(Uri uri) {
        return uri != null && ("https".equalsIgnoreCase(uri.getScheme()) || "http".equalsIgnoreCase(uri.getScheme()))
                && !TextUtils.isEmpty(uri.getHost()) && uri.getUserInfo() == null;
    }

    private void openExternal(Intent intent) {
        if (Intent.ACTION_VIEW.equals(intent.getAction()) && isWeb(intent.getData())) {
            change("new", "", intent.getData().toString());
        }
    }

    private void dismissInput() {
        address.clearFocus();
        getSystemService(InputMethodManager.class).hideSoftInputFromWindow(address.getWindowToken(), 0);
    }

    private void load(String url) {
        if (page == null || !isWeb(Uri.parse(url))) return;
        hideFind();
        dismissInput();
        findViewById(R.id.home).setVisibility(View.GONE);
        page.setVisibility(View.VISIBLE);
        page.requestFocus();
        page.loadUrl(url);
    }

    private void render(JSONObject state) {
        tabs = state.optJSONArray("tabs");
        engine = state.optString("engine");
        counter.setText(String.valueOf(tabs.length()));
        counter.setContentDescription(getString(R.string.count, tabs.length()));
        setBookmark(state.optBoolean("saved"));
        String selected = "";
        String url = "";
        java.util.HashSet<String> ids = new java.util.HashSet<>();
        for (int i = 0; i < tabs.length(); i++) {
            JSONObject tab = tabs.optJSONObject(i);
            ids.add(tab.optString("id"));
            if (tab.optBoolean("active")) {
                selected = tab.optString("id");
                url = tab.optString("url");
            }
        }
        if (!active.equals(selected) || page == null) {
            hideFind();
            dismissInput();
            if (page != null) {
                content.removeView(page);
                page.onPause();
            }
            active = selected;
            boolean fresh = !pages.containsKey(active);
            page = pages.computeIfAbsent(active, this::createPage);
            content.addView(page);
            page.onResume();
            boolean home = fresh ? url.isEmpty() : page.getVisibility() != View.VISIBLE;
            findViewById(R.id.home).setVisibility(home ? View.VISIBLE : View.GONE);
            page.setVisibility(home ? View.INVISIBLE : View.VISIBLE);
            if (fresh && !home) load(url);
        }
        for (String key : pages.keySet().toArray(new String[0])) {
            if (!ids.contains(key) || (pages.size() > 5 && !key.equals(active))) {
                pages.remove(key).destroy();
            }
        }
        updateControls();
    }

    private WebView createPage(String id) {
        WebView view = new WebView(this);
        WebSettings settings = view.getSettings();
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setGeolocationEnabled(false);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setUseWideViewPort(true);
        settings.setLoadWithOverviewMode(true);
        settings.setBuiltInZoomControls(true);
        settings.setDisplayZoomControls(false);
        CookieManager.getInstance().setAcceptThirdPartyCookies(view, false);
        view.setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView source, WebResourceRequest request) {
                return !isWeb(request.getUrl());
            }

            @Override public void onPageStarted(WebView source, String url, Bitmap favicon) {
                if (page == source) {
                    hideFind();
                    updateControls();
                    if (!address.hasFocus()) address.setText(url);
                    setBookmark(false);
                }
            }

            @Override public void onPageFinished(WebView source, String url) {
                if (url != null && url.equals(source.getUrl()) && isWeb(Uri.parse(url))) {
                    send("visit", id, url, source.getTitle(), BrowserActivity.this::render);
                }
                if (page == source) updateControls();
            }

            @Override public void doUpdateVisitedHistory(WebView source, String url, boolean reload) {
                if (page == source) updateControls();
            }

            @Override public boolean onRenderProcessGone(WebView source, RenderProcessGoneDetail detail) {
                String restoreUrl = source.getUrl();
                if (source == findTarget) closeFindSurface();
                content.removeView(source);
                pages.remove(id);
                source.destroy();
                if (source == page) {
                    page = createPage(id);
                    pages.put(id, page);
                    content.addView(page);
                    boolean canRestore = restoreUrl != null && isWeb(Uri.parse(restoreUrl));
                    page.setVisibility(canRestore ? View.VISIBLE : View.INVISIBLE);
                    findViewById(R.id.home).setVisibility(canRestore ? View.GONE : View.VISIBLE);
                    updateControls();
                    message(R.string.site_crashed);
                    if (canRestore) load(restoreUrl);
                }
                return true;
            }
        });
        view.setWebChromeClient(new WebChromeClient() {
            @Override public void onProgressChanged(WebView source, int percent) {
                if (page == source) showProgress(percent);
            }
        });
        view.setDownloadListener((url, userAgent, disposition, mime, length) -> {
            if (view == page && !isFinishing() && !isDestroyed()) {
                downloads.ask(url, disposition, mime, view.getUrl());
            }
        });
        view.setOnLongClickListener(v -> {
            WebView.HitTestResult hit = view.getHitTestResult();
            if (hit.getType() != WebView.HitTestResult.SRC_ANCHOR_TYPE || hit.getExtra() == null
                    || !isWeb(Uri.parse(hit.getExtra()))) return false;
            new AlertDialog.Builder(this).setMessage(hit.getExtra())
                    .setPositiveButton(R.string.new_tab, (d, which) -> change("new", "", hit.getExtra()))
                    .setNegativeButton(android.R.string.cancel, null).show();
            return true;
        });
        return view;
    }

    private void showProgress(int percent) {
        progress.setProgress(percent);
        progress.setVisibility(percent > 0 && percent < 100 ? View.VISIBLE : View.INVISIBLE);
    }

    private void enable(int id, boolean allowed) {
        View control = findViewById(id);
        control.setEnabled(allowed);
        control.setAlpha(allowed ? 1f : .35f);
    }

    private void updateControls() {
        if (findTarget != null && findTarget != page) hideFind();
        String url = page == null ? null : page.getUrl();
        if (!address.hasFocus()) {
            address.setText(url);
            address.setSelection(0);
        }
        enable(R.id.back, page != null && page.canGoBack());
        enable(R.id.forward, page != null && page.canGoForward());
        enable(R.id.reload, url != null);
        enable(R.id.bookmark, url != null && isWeb(Uri.parse(url)));
        showProgress(page == null ? 100 : page.getProgress());
    }

    private void setBookmark(boolean saved) {
        star.setImageResource(saved ? R.drawable.saved : R.drawable.bookmark);
        star.setContentDescription(getString(saved ? R.string.remove_bookmark : R.string.bookmark));
    }

    private void toggleBookmark(String url, String title) {
        if (url == null) return;
        send("bookmark", active, url, title, result -> {
            boolean saved = result.optBoolean("saved");
            if (page != null && url.equals(page.getUrl())) setBookmark(saved);
            message(saved ? R.string.saved : R.string.removed);
        });
    }

    private void showFind() {
        String url = page == null ? null : page.getUrl();
        if (url == null || !isWeb(Uri.parse(url))) return;
        if (findTarget == page) {
            findQuery.requestFocus();
            getSystemService(InputMethodManager.class).showSoftInput(findQuery, InputMethodManager.SHOW_IMPLICIT);
            return;
        }
        dismissInput();
        findTarget = page;
        WebView target = findTarget;
        target.setFindListener((index, count, done) -> {
            if (!done || target != findTarget || findQuery.length() == 0) return;
            findCount.setText(getString(R.string.find_count, count == 0 ? 0 : index + 1, count));
            enable(R.id.find_previous, count > 1);
            enable(R.id.find_next, count > 1);
        });
        findCount.setText("");
        enable(R.id.find_previous, false);
        enable(R.id.find_next, false);
        findRow.setVisibility(View.VISIBLE);
        findQuery.requestFocus();
        getSystemService(InputMethodManager.class).showSoftInput(findQuery, InputMethodManager.SHOW_IMPLICIT);
    }

    private void moveFind(boolean forward) {
        if (findTarget != null && findQuery.length() > 0) findTarget.findNext(forward);
    }

    private void hideFind() {
        if (findTarget == null) return;
        WebView target = findTarget;
        target.setFindListener(null);
        target.clearMatches();
        closeFindSurface();
    }

    private void closeFindSurface() {
        findTarget = null;
        getSystemService(InputMethodManager.class).hideSoftInputFromWindow(findQuery.getWindowToken(), 0);
        findQuery.setText("");
        findRow.setVisibility(View.GONE);
    }

    private void menu(View anchor) {
        PopupMenu menu = new PopupMenu(this, anchor);
        int[] actions = {R.string.new_tab, R.string.find, R.string.bookmarks, R.string.history, R.string.downloads,
                R.string.share, R.string.engine, R.string.privacy, R.string.releases};
        for (int action : actions) {
            menu.getMenu().add(0, action, 0, action)
                    .setEnabled((action != R.string.share && action != R.string.find)
                            || (page != null && page.getUrl() != null));
        }
        menu.setOnMenuItemClickListener(item -> {
            int action = item.getItemId();
            if (action == R.string.new_tab) change("new", "", "");
            if (action == R.string.find) showFind();
            if (action == R.string.bookmarks) library("bookmarks");
            if (action == R.string.history) library("history");
            if (action == R.string.releases) change("new", "", RELEASE_PAGE);
            if (action == R.string.downloads) {
                try {
                    startActivity(new Intent(DownloadManager.ACTION_VIEW_DOWNLOADS));
                } catch (ActivityNotFoundException e) {
                    message(R.string.download_open_error);
                }
            }
            if (action == R.string.share && page != null) {
                Intent share = new Intent(Intent.ACTION_SEND).setType("text/plain")
                        .putExtra(Intent.EXTRA_TEXT, page.getUrl());
                startActivity(Intent.createChooser(share, getString(R.string.share)));
            }
            if (action == R.string.engine) {
                new AlertDialog.Builder(this).setTitle(R.string.engine)
                        .setSingleChoiceItems(new String[]{"Google", "DuckDuckGo", "Bing", "Brave"},
                                Arrays.asList(ENGINES).indexOf(engine), (d, i) -> {
                                    change("engine", "", ENGINES[i]);
                                    d.dismiss();
                                }).show();
            }
            if (action == R.string.privacy) {
                new AlertDialog.Builder(this).setMessage(R.string.confirm_privacy)
                        .setNegativeButton(android.R.string.cancel, null)
                        .setPositiveButton(R.string.privacy, (d, i) -> {
                            if (page != null) page.clearCache(true);
                            WebStorage.getInstance().deleteAllData();
                            CookieManager.getInstance().removeAllCookies(removed -> {
                                CookieManager.getInstance().flush();
                                message(R.string.site_cleared);
                            });
                        }).show();
            }
            return true;
        });
        menu.show();
    }

    private void library(String kind) {
        send(kind, "", "", "", result -> entries(kind, result.optJSONArray("items")));
    }

    private void entries(String kind, JSONArray items) {
        boolean switcher = "tabs".equals(kind);
        boolean history = "history".equals(kind);
        AlertDialog.Builder box = new AlertDialog.Builder(this)
                .setTitle(switcher ? R.string.tabs : history ? R.string.history : R.string.bookmarks)
                .setNegativeButton(android.R.string.cancel, null);
        if (switcher) {
            box.setPositiveButton(R.string.new_tab, (d, i) -> change("new", "", ""));
        } else if (history && items.length() > 0) {
            box.setPositiveButton(R.string.clear_history, (d, i) ->
                new AlertDialog.Builder(this).setMessage(R.string.confirm_clear)
                    .setNegativeButton(android.R.string.cancel, null)
                    .setPositiveButton(R.string.clear_history, (dlg, which) ->
                        send("clear_history", "", "", "", result -> {
                            for (WebView view : pages.values()) view.clearHistory();
                        })).show());
        }
        if (items.length() == 0) {
            box.setMessage(R.string.empty).show();
            return;
        }
        AlertDialog dialog = box.create();
        BaseAdapter adapter = new BaseAdapter() {
            @Override public int getCount() { return items.length(); }
            @Override public JSONObject getItem(int i) { return items.optJSONObject(i); }
            @Override public long getItemId(int i) { return i; }
            @Override public View getView(int i, View row, ViewGroup parent) {
                if (row == null) row = getLayoutInflater().inflate(R.layout.entry, parent, false);
                JSONObject item = getItem(i);
                String url = item.optString("url");
                String label = item.optString("title");
                if (label.isEmpty()) label = url.isEmpty() ? getString(R.string.new_tab) : url;
                TextView top = row.findViewById(R.id.title);
                top.setText(item.optBoolean("active") ? getString(R.string.current, label) : label);
                TextView bottom = row.findViewById(R.id.url);
                bottom.setText(url);
                View close = row.findViewById(R.id.close);
                close.setVisibility(history ? View.GONE : View.VISIBLE);
                close.setContentDescription(getString(switcher ? R.string.close : R.string.remove_bookmark));
                close.setOnClickListener(v -> {
                    dialog.dismiss();
                    if (switcher) change("close", item.optString("id"), "");
                    else toggleBookmark(url, item.optString("title"));
                });
                return row;
            }
        };
        android.widget.ListView list = new android.widget.ListView(this);
        list.setAdapter(adapter);
        list.setOnItemClickListener((parent, row, index, rowId) -> {
            dialog.dismiss();
            JSONObject entry = items.optJSONObject(index);
            if (switcher) change("select", entry.optString("id"), "");
            else load(entry.optString("url"));
        });
        dialog.setView(list);
        dialog.show();
    }

    @Override public void onRequestPermissionsResult(int code, String[] permissions, int[] results) {
        super.onRequestPermissionsResult(code, permissions, results);
        downloads.onPermission(code, results);
    }

    @Override protected void onActivityResult(int code, int result, Intent data) {
        super.onActivityResult(code, result, data);
        downloads.onActivityResult(code, result, data);
    }

    @Override public void onBackPressed() {
        if (findTarget != null) {
            hideFind();
            return;
        }
        if (address.hasFocus()) dismissInput();
        else if (page != null && page.canGoBack()) page.goBack();
        else if (tabs.length() > 1) change("close", active, "");
        else super.onBackPressed();
    }

    @Override protected void onPause() {
        if (page != null) page.onPause();
        super.onPause();
    }

    @Override protected void onStop() {
        storage.execute(() -> CookieManager.getInstance().flush());
        super.onStop();
    }

    @Override protected void onResume() {
        super.onResume();
        if (page != null) page.onResume();
    }

    @Override protected void onDestroy() {
        if (page != null) content.removeView(page);
        for (WebView view : pages.values()) view.destroy();
        pages.clear();
        page = null;
        super.onDestroy();
    }
}
