package com.dardcor.nexora;

import java.net.URI;
import java.net.URISyntaxException;

final class DownloadOrigin {
    private DownloadOrigin() {}

    static boolean matchesHttps(String expected, String candidate) {
        if (expected == null || candidate == null) return false;
        try {
            URI left = new URI(expected);
            URI right = new URI(candidate);
            return "https".equalsIgnoreCase(left.getScheme())
                    && "https".equalsIgnoreCase(right.getScheme())
                    && left.getUserInfo() == null && right.getUserInfo() == null
                    && left.getHost() != null && right.getHost() != null
                    && left.getHost().equalsIgnoreCase(right.getHost())
                    && port(left) == port(right);
        } catch (URISyntaxException invalid) {
            return false;
        }
    }

    private static int port(URI uri) {
        return uri.getPort() == -1 ? 443 : uri.getPort();
    }
}
