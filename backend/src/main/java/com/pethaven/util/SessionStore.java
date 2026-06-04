package com.pethaven.util;

import jakarta.servlet.http.HttpSession;
import java.util.concurrent.ConcurrentHashMap;

/**
 * In-memory session store keyed by session token.
 * Used so the frontend can pass X-Session-Id header instead of relying on
 * cross-port SameSite cookies (which browsers block by default).
 *
 * Idle-timeout policy: a session whose last request was &gt; IDLE_TIMEOUT_MS ago
 * is treated as expired — get() removes it and returns null. This lets the
 * frontend's 401 handler clear local state and bounce the user to /.
 */
public class SessionStore {
    /** 30 minutes — change here to tune. */
    public static final long IDLE_TIMEOUT_MS = 30L * 60L * 1000L;

    private static final ConcurrentHashMap<String, HttpSession> store = new ConcurrentHashMap<>();
    private static final ConcurrentHashMap<String, Long> lastSeen = new ConcurrentHashMap<>();

    public static void put(String token, HttpSession session) {
        store.put(token, session);
        lastSeen.put(token, System.currentTimeMillis());
    }

    public static HttpSession get(String token) {
        HttpSession session = store.get(token);
        if (session == null) return null;
        try {
            // Check session is still valid (throws if Tomcat already invalidated it)
            session.getAttribute("userId");
        } catch (IllegalStateException e) {
            remove(token);
            return null;
        }
        // Idle-timeout: if last request was > 30 min ago, drop the session.
        Long last = lastSeen.get(token);
        long now = System.currentTimeMillis();
        if (last != null && (now - last) > IDLE_TIMEOUT_MS) {
            try { session.invalidate(); } catch (IllegalStateException ignored) {}
            remove(token);
            return null;
        }
        lastSeen.put(token, now);
        return session;
    }

    public static void remove(String token) {
        store.remove(token);
        lastSeen.remove(token);
    }
}
