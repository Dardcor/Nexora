package com.dardcor.nexora;

public final class DownloadOriginTest {
    public static void main(String[] args) {
        check(true, "https://example.org/page", "https://EXAMPLE.org:443/files/report.pdf");
        check(true, "https://example.org:8443/page", "https://example.org:8443/files/report.pdf");
        check(false, "https://example.org/page", "https://downloads.example.org/files/report.pdf");
        check(false, "https://example.org/page", "https://example.org:8443/files/report.pdf");
        check(false, "https://example.org/page", "http://example.org/files/report.pdf");
        check(false, "http://example.org/page", "http://example.org/files/report.pdf");
        check(false, "https://example.org/page", "/files/report.pdf");
        check(false, null, "https://example.org/files/report.pdf");
        System.out.println("Download origin checks passed.");
    }

    private static void check(boolean expected, String source, String target) {
        if (DownloadOrigin.matchesHttps(source, target) != expected) {
            throw new AssertionError("Unexpected result for " + source + " and " + target);
        }
    }
}
