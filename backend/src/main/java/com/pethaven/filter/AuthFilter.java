package com.pethaven.filter;

import jakarta.servlet.*;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.util.Set;

/**
 * Auth Filter: validates session from X-Session-Id header or Cookie.
 * Attaches user info to request attributes.
 * Public endpoints that don't require auth:
 *   POST /api/auth/login
 *   POST /api/auth/register
 *   POST /api/auth/forgot-password
 *   POST /api/auth/reset-password
 *   POST /api/auth/setup-account  (由前台建立的新顧客首次啟用帳號，在未登入狀態下執行)
 */
public class AuthFilter implements Filter {

    private static final Set<String> PUBLIC_PATHS = Set.of(
            "/api/auth/login",
            "/api/auth/register",
            "/api/auth/forgot-password",
            "/api/auth/reset-password",
            "/api/auth/setup-account"
    );

    // GET-only public paths (public read, auth required for write)
    private static final Set<String> PUBLIC_GET_PATHS = Set.of(
            "/api/reviews",
            "/api/auth/check-account",
            "/api/auth/check-phone"
    );

    @Override
    public void doFilter(ServletRequest request, ServletResponse response, FilterChain chain)
            throws IOException, ServletException {
        HttpServletRequest req = (HttpServletRequest) request;
        HttpServletResponse resp = (HttpServletResponse) response;

        String path = req.getServletPath() + (req.getPathInfo() != null ? req.getPathInfo() : "");

        // Allow public endpoints
        if (PUBLIC_PATHS.contains(path) || req.getMethod().equalsIgnoreCase("OPTIONS")) {
            chain.doFilter(request, response);
            return;
        }

        // Allow public GET-only endpoints (e.g. homepage review carousel)
        if ("GET".equalsIgnoreCase(req.getMethod()) && PUBLIC_GET_PATHS.contains(path)) {
            chain.doFilter(request, response);
            return;
        }

        // Check session: try X-Session-Id header, then cookie
        HttpSession session = req.getSession(false);
        String sessionIdHeader = req.getHeader("X-Session-Id");
        if ((session == null || session.getAttribute("userId") == null) && sessionIdHeader != null && !sessionIdHeader.isBlank()) {
            session = com.pethaven.util.SessionStore.get(sessionIdHeader);
        }
        if (session == null || session.getAttribute("userId") == null) {
            resp.setStatus(401);
            resp.setContentType("application/json;charset=UTF-8");
            resp.getWriter().write("{\"error\":\"未登入\"}");
            return;
        }

        // Attach session attributes as request attributes so servlets don't need getSession()
        req.setAttribute("userId", session.getAttribute("userId"));
        req.setAttribute("role", session.getAttribute("role"));
        req.setAttribute("name", session.getAttribute("name"));
        req.setAttribute("__session", session);

        chain.doFilter(request, response);
    }
}
