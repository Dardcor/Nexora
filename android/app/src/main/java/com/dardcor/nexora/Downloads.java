package com.dardcor.nexora;

import android.Manifest;
import android.app.Activity;
import android.app.AlertDialog;
import android.app.DownloadManager;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.provider.DocumentsContract;
import android.webkit.CookieManager;
import android.webkit.URLUtil;
import android.widget.Toast;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URI;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

final class Downloads {
    private static final int REQUEST_STORAGE = 11;
    private static final int REQUEST_SAVE_DOCUMENT = 12;
    private static final ExecutorService transfers = Executors.newSingleThreadExecutor();
    private final Activity activity;
    private DownloadManager.Request pending;
    private String pendingSiteDownload;
    private String filename;

    Downloads(Activity activity) {
        this.activity = activity;
    }

    void ask(String url, String disposition, String mime, String sourcePage) {
        if (url == null) {
            notifyUser(R.string.download_error);
            return;
        }
        Uri uri = Uri.parse(url);
        if (!BrowserActivity.isWeb(uri)) {
            notifyUser(R.string.download_error);
            return;
        }
        String suggested = URLUtil.guessFileName(url, disposition, mime)
                .replaceAll("[\\\\/\\p{Cntrl}\\p{Cf}]", "_").replaceFirst("^\\.+", "");
        String name = suggested.trim().isEmpty() ? "download" : suggested;
        new AlertDialog.Builder(activity)
                .setMessage(activity.getString(R.string.download_prompt, name, uri.getHost()))
                .setNegativeButton(android.R.string.cancel, null)
                .setPositiveButton(R.string.download, (dialog, which) -> start(uri, name, mime, sourcePage))
                .show();
    }

    private void start(Uri uri, String name, String mime, String sourcePage) {
        if (pending != null || pendingSiteDownload != null) {
            notifyUser(R.string.download_busy);
            return;
        }
        String target = uri.toString();
        if (DownloadOrigin.matchesHttps(sourcePage, target)) {
            String cookies = CookieManager.getInstance().getCookie(target);
            if (cookies != null && !cookies.trim().isEmpty()) {
                saveSiteDownload(target, name, mime);
                return;
            }
        }
        filename = name;
        pending = new DownloadManager.Request(uri).setTitle(name)
                .setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
        if (Build.VERSION.SDK_INT < 29 &&
                activity.checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) != PackageManager.PERMISSION_GRANTED) {
            activity.requestPermissions(new String[]{Manifest.permission.WRITE_EXTERNAL_STORAGE}, REQUEST_STORAGE);
        } else {
            enqueue();
        }
    }

    private void saveSiteDownload(String source, String name, String mime) {
        pendingSiteDownload = source;
        String contentType = mime != null && mime.matches("[a-zA-Z0-9.+-]+/[a-zA-Z0-9.+-]+")
                ? mime : "application/octet-stream";
        Intent chooseFile = new Intent(Intent.ACTION_CREATE_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE)
                .setType(contentType)
                .putExtra(Intent.EXTRA_TITLE, name)
                .putExtra(Intent.EXTRA_LOCAL_ONLY, true);
        try {
            activity.startActivityForResult(chooseFile, REQUEST_SAVE_DOCUMENT);
        } catch (ActivityNotFoundException error) {
            pendingSiteDownload = null;
            notifyUser(R.string.download_error);
        }
    }

    void onActivityResult(int code, int result, Intent intent) {
        if (code != REQUEST_SAVE_DOCUMENT) return;
        String source = pendingSiteDownload;
        pendingSiteDownload = null;
        Uri destination = intent == null ? null : intent.getData();
        if (result != Activity.RESULT_OK || destination == null) return;
        if (source == null) {
            discardDocument(destination);
            notifyUser(R.string.download_error);
            return;
        }
        notifyUser(R.string.download_started);
        transfers.execute(() -> {
            try {
                transferSiteFile(source, destination);
                activity.runOnUiThread(() -> notifyUser(R.string.download_saved));
            } catch (IOException | RuntimeException failure) {
                discardDocument(destination);
                activity.runOnUiThread(() -> notifyUser(R.string.download_error));
            }
        });
    }

    private void transferSiteFile(String source, Uri destination) throws IOException {
        URI location = URI.create(source);
        for (int hop = 0; hop < 6; hop++) {
            if (!DownloadOrigin.matchesHttps(source, location.toString())) {
                throw new IOException("The download moved to another site.");
            }
            HttpURLConnection connection = (HttpURLConnection) location.toURL().openConnection();
            try {
                connection.setInstanceFollowRedirects(false);
                connection.setConnectTimeout(15000);
                connection.setReadTimeout(30000);
                connection.setUseCaches(false);
                String cookies = CookieManager.getInstance().getCookie(location.toString());
                if (cookies != null && !cookies.trim().isEmpty()) connection.setRequestProperty("Cookie", cookies);
                int status = connection.getResponseCode();
                if (status == 301 || status == 302 || status == 303 || status == 307 || status == 308) {
                    String next = connection.getHeaderField("Location");
                    if (next == null) throw new IOException("No redirect location.");
                    location = location.resolve(next);
                    continue;
                }
                if (status != HttpURLConnection.HTTP_OK) throw new IOException("The site did not return the file.");
                try (InputStream input = connection.getInputStream();
                     OutputStream output = activity.getContentResolver().openOutputStream(destination, "wt")) {
                    if (output == null) throw new IOException("Cannot write to the selected file.");
                    byte[] buffer = new byte[32768];
                    for (int read; (read = input.read(buffer)) != -1;) output.write(buffer, 0, read);
                }
                return;
            } finally {
                connection.disconnect();
            }
        }
        throw new IOException("Too many redirects.");
    }

    private void discardDocument(Uri document) {
        try {
            DocumentsContract.deleteDocument(activity.getContentResolver(), document);
        } catch (IOException | RuntimeException ignored) {
        }
    }

    void onPermission(int code, int[] results) {
        if (code != REQUEST_STORAGE || pending == null) return;
        if (results.length > 0 && results[0] == PackageManager.PERMISSION_GRANTED) {
            enqueue();
        } else {
            pending = null;
            notifyUser(R.string.download_error);
        }
    }

    private void enqueue() {
        try {
            pending.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, filename);
            activity.getSystemService(DownloadManager.class).enqueue(pending);
            notifyUser(R.string.download_started);
        } catch (RuntimeException error) {
            notifyUser(R.string.download_error);
        } finally {
            pending = null;
        }
    }

    private void notifyUser(int message) {
        Toast.makeText(activity, message, Toast.LENGTH_SHORT).show();
    }
}
