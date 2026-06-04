package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;
import org.mindrot.jbcrypt.BCrypt;

import java.io.IOException;
import java.sql.*;
import java.util.HashMap;
import java.util.Map;
import java.util.regex.Pattern;

/**
 * Feature: 登入, 會員註冊, 忘記密碼, 首次改密碼
 */
public class AuthServlet extends HttpServlet {

    private static final Pattern PHONE_PATTERN = Pattern.compile("^09\\d{8}$");
    private static final Pattern ACCOUNT_PATTERN = Pattern.compile("^[a-zA-Z0-9]{4,20}$");

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String path = req.getPathInfo();
        if (path == null) path = "";

        switch (path) {
            case "/login"           -> handleLogin(req, resp);
            case "/logout"          -> handleLogout(req, resp);
            case "/register"        -> handleRegister(req, resp);
            case "/forgot-password" -> handleForgotPassword(req, resp);
            case "/reset-password"  -> handleResetPassword(req, resp);
            case "/first-change-password" -> handleFirstChangePassword(req, resp);
            case "/setup-account" -> handleSetupAccount(req, resp);
            default -> JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String path = req.getPathInfo();
        if ("/me".equals(path)) {
            handleMe(req, resp);
        } else if ("/check-account".equals(path)) {
            handleCheckAccount(req, resp);
        } else if ("/check-phone".equals(path)) {
            handleCheckPhone(req, resp);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    private void handleCheckAccount(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String username = req.getParameter("username");
        if (username == null || username.isBlank()) {
            JsonUtil.ok(resp, Map.of("available", false, "message", "帳號不可為空"));
            return;
        }
        if (!ACCOUNT_PATTERN.matcher(username).matches()) {
            JsonUtil.ok(resp, Map.of("available", false, "message", "帳號須為 4–20 字元英數字"));
            return;
        }
        try (Connection conn = DatabasePool.getConnection();
             PreparedStatement ps = conn.prepareStatement("SELECT id FROM users WHERE account = ?")) {
            ps.setString(1, username);
            boolean taken = ps.executeQuery().next();
            if (taken) {
                JsonUtil.ok(resp, Map.of("available", false, "message", "帳號已被使用"));
            } else {
                JsonUtil.ok(resp, Map.of("available", true, "message", "帳號可使用"));
            }
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, "伺服器錯誤");
        }
    }

    private void handleCheckPhone(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String phone = req.getParameter("phone");
        if (phone == null || phone.isBlank()) {
            JsonUtil.ok(resp, Map.of("available", false, "message", "電話不可為空"));
            return;
        }
        if (!PHONE_PATTERN.matcher(phone).matches()) {
            JsonUtil.ok(resp, Map.of("available", false, "message", "電話須為台灣手機格式（09開頭，共10碼）"));
            return;
        }
        try (Connection conn = DatabasePool.getConnection();
             PreparedStatement ps = conn.prepareStatement("SELECT id FROM users WHERE phone = ?")) {
            ps.setString(1, phone);
            boolean taken = ps.executeQuery().next();
            if (taken) {
                JsonUtil.ok(resp, Map.of("available", false, "message", "電話已被其他帳號綁定"));
            } else {
                JsonUtil.ok(resp, Map.of("available", true, "message", "電話可使用"));
            }
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, "伺服器錯誤");
        }
    }

    /**
     * Feature: 登入
     * Rule: 帳號密碼正確，登入成功後依角色導向對應介面
     * Rule: 帳號或密碼錯誤，登入失敗
     * Rule: 帳號或密碼尚未設定的帳號禁止登入
     * Rule: 停用帳號禁止登入
     * Rule: 內部員工首次登入（is_first_login = true）必須先完成改密碼，否則不得進入系統
     */
    private void handleLogin(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        String username = (String) body.get("username");
        String password = (String) body.get("password");

        if (username == null || username.isBlank() || password == null || password.isBlank()) {
            JsonUtil.badRequest(resp, "帳號與密碼不可為空");
            return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // Rule: 帳號或密碼尚未設定的帳號禁止登入
            PreparedStatement ps = conn.prepareStatement(
                "SELECT id, name, account, password_hash, role, account_status, is_first_login " +
                "FROM users WHERE account = ? AND account IS NOT NULL AND password_hash IS NOT NULL");
            ps.setString(1, username);
            ResultSet rs = ps.executeQuery();

            if (!rs.next()) {
                // Rule: 帳號不存在，無法登入
                JsonUtil.error(resp, 401, "帳號或密碼錯誤");
                return;
            }

            String passwordHash = rs.getString("password_hash");
            // jbcrypt only accepts $2a$ prefix; normalize $2b$ hashes produced by Node bcryptjs
            if (passwordHash != null && passwordHash.startsWith("$2b$")) {
                passwordHash = "$2a$" + passwordHash.substring(4);
            }
            // Rule: 帳號或密碼錯誤，登入失敗
            if (!BCrypt.checkpw(password, passwordHash)) {
                JsonUtil.error(resp, 401, "帳號或密碼錯誤");
                return;
            }

            String accountStatus = rs.getString("account_status");
            // Rule: 停用帳號禁止登入
            if ("停用".equals(accountStatus)) {
                JsonUtil.error(resp, 403, "帳號已停用");
                return;
            }
            // Rule: 未啟用帳號（由櫃檯建立尚未完成首次設定）禁止登入
            if ("未啟用".equals(accountStatus)) {
                JsonUtil.error(resp, 403, "帳號尚未啟用，請至「首次啟用」完成帳號設定");
                return;
            }

            boolean isFirstLogin = rs.getBoolean("is_first_login");
            int userId = rs.getInt("id");
            String role = rs.getString("role");
            String name = rs.getString("name");

            // Create session
            HttpSession session = req.getSession(true);
            session.setAttribute("userId", userId);
            session.setAttribute("role", role);
            session.setAttribute("name", name);

            // Store session by ID so frontend can use X-Session-Id header (cross-port)
            String sessionToken = session.getId();
            com.pethaven.util.SessionStore.put(sessionToken, session);

            Map<String, Object> result = new HashMap<>();
            result.put("userId", userId);
            result.put("role", role);
            result.put("name", name);
            result.put("isFirstLogin", isFirstLogin);
            result.put("sessionToken", sessionToken);

            // Rule: 內部員工首次登入（is_first_login = true）必須先完成改密碼
            if (isFirstLogin && !"Member".equals(role)) {
                result.put("redirectTo", "first-change-password");
            } else {
                result.put("redirectTo", getRoleRedirect(role));
            }

            JsonUtil.ok(resp, result);

        } catch (SQLException e) {
            JsonUtil.error(resp, 500, "伺服器錯誤: " + e.getMessage());
        }
    }

    private String getRoleRedirect(String role) {
        return switch (role) {
            case "Member"          -> "member";
            case "Front Desk"      -> "front-desk";
            case "Groomer"         -> "groomer";
            case "Administrator"   -> "admin";
            default                -> "member";
        };
    }

    private void handleLogout(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String sessionIdHeader = req.getHeader("X-Session-Id");
        if (sessionIdHeader != null) {
            com.pethaven.util.SessionStore.remove(sessionIdHeader);
        }
        HttpSession session = req.getSession(false);
        if (session != null) {
            com.pethaven.util.SessionStore.remove(session.getId());
            session.invalidate();
        }
        JsonUtil.ok(resp, Map.of("message", "已登出"));
    }

    private void handleMe(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        // AuthFilter already resolved X-Session-Id and set request attributes
        Object userId = req.getAttribute("userId");
        if (userId == null) {
            HttpSession session = req.getSession(false);
            if (session == null || session.getAttribute("userId") == null) {
                JsonUtil.unauthorized(resp);
                return;
            }
            userId = session.getAttribute("userId");
            JsonUtil.ok(resp, Map.of(
                "userId", userId,
                "role", session.getAttribute("role"),
                "name", session.getAttribute("name")
            ));
            return;
        }
        JsonUtil.ok(resp, Map.of(
            "userId", userId,
            "role", req.getAttribute("role"),
            "name", req.getAttribute("name")
        ));
    }

    /**
     * Feature: 會員註冊
     * Rule: 註冊欄位須完整填寫（姓名、帳號、密碼、確認密碼、電話）
     * Rule: 帳號須為 4–20 字元英數字
     * Rule: 帳號須唯一，不可重複
     * Rule: 密碼須至少 8 字元
     * Rule: 確認密碼須與密碼一致
     * Rule: 電話須為台灣手機格式（09開頭，共10碼）
     * Rule: 電話不可重複綁定不同帳號
     */
    private void handleRegister(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        String name = (String) body.get("name");
        String username = (String) body.get("username");
        String password = (String) body.get("password");
        String confirmPassword = (String) body.get("confirm_password");
        String phone = (String) body.get("phone");

        // Rule: 欄位須完整填寫
        if (name == null || name.isBlank()) { JsonUtil.badRequest(resp, "姓名不可為空"); return; }
        if (username == null || username.isBlank()) { JsonUtil.badRequest(resp, "帳號不可為空"); return; }
        if (phone == null || phone.isBlank()) { JsonUtil.badRequest(resp, "電話不可為空"); return; }

        // Rule: 帳號須為 4–20 字元英數字
        if (!ACCOUNT_PATTERN.matcher(username).matches()) {
            JsonUtil.badRequest(resp, "帳號須為 4–20 字元英數字"); return;
        }

        // Rule: 密碼須至少 8 字元
        if (password == null || password.length() < 8) {
            JsonUtil.badRequest(resp, "密碼須至少 8 字元"); return;
        }

        // Rule: 確認密碼須與密碼一致
        if (!password.equals(confirmPassword)) {
            JsonUtil.badRequest(resp, "確認密碼與密碼不符"); return;
        }

        // Rule: 電話須為台灣手機格式
        if (!PHONE_PATTERN.matcher(phone).matches()) {
            JsonUtil.badRequest(resp, "電話須為台灣手機格式（09開頭，共10碼）"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // Rule: 帳號須唯一
            PreparedStatement checkAccount = conn.prepareStatement("SELECT id FROM users WHERE account = ?");
            checkAccount.setString(1, username);
            if (checkAccount.executeQuery().next()) {
                JsonUtil.badRequest(resp, "帳號已被使用"); return;
            }

            // Rule: 電話不可重複
            PreparedStatement checkPhone = conn.prepareStatement("SELECT id FROM users WHERE phone = ?");
            checkPhone.setString(1, phone);
            if (checkPhone.executeQuery().next()) {
                JsonUtil.badRequest(resp, "電話已被其他帳號綁定"); return;
            }

            String hash = BCrypt.hashpw(password, BCrypt.gensalt());
            long now = System.currentTimeMillis();
            PreparedStatement insert = conn.prepareStatement(
                "INSERT INTO users (name, account, password_hash, phone, role, account_status, is_first_login, password_reset_unlocked, created_at, updated_at) " +
                "VALUES (?, ?, ?, ?, 'Member', '啟用', true, false, ?, ?)", Statement.RETURN_GENERATED_KEYS);
            insert.setString(1, name);
            insert.setString(2, username);
            insert.setString(3, hash);
            insert.setString(4, phone);
            insert.setLong(5, now);
            insert.setLong(6, now);
            insert.executeUpdate();

            ResultSet keys = insert.getGeneratedKeys();
            keys.next();
            int newId = keys.getInt(1);

            // Auto-login: create session so frontend can proceed directly to dashboard
            HttpSession session = req.getSession(true);
            session.setAttribute("userId", newId);
            session.setAttribute("role", "Member");
            session.setAttribute("name", name);
            String sessionToken = session.getId();
            com.pethaven.util.SessionStore.put(sessionToken, session);

            Map<String, Object> registerResult = new HashMap<>();
            registerResult.put("userId", newId);
            registerResult.put("name", name);
            registerResult.put("role", "Member");
            registerResult.put("isFirstLogin", true);
            registerResult.put("sessionToken", sessionToken);
            registerResult.put("redirectTo", "member");
            registerResult.put("message", "註冊成功");
            JsonUtil.created(resp, registerResult);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, "伺服器錯誤: " + e.getMessage());
        }
    }

    /**
     * Feature: 忘記密碼
     * Rule: 電話須為帳號已綁定的號碼
     */
    private void handleForgotPassword(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        String phone = (String) body.get("phone");

        if (phone == null || phone.isBlank()) {
            JsonUtil.badRequest(resp, "電話不可為空"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement("SELECT id FROM users WHERE phone = ?");
            ps.setString(1, phone);
            ResultSet rs = ps.executeQuery();

            if (!rs.next()) {
                JsonUtil.badRequest(resp, "電話未綁定任何帳號"); return;
            }

            JsonUtil.ok(resp, Map.of("message", "電話確認成功，請聯繫門市解鎖重設權限"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, "伺服器錯誤: " + e.getMessage());
        }
    }

    /**
     * Feature: 忘記密碼
     * Rule: 重設密碼前須由櫃檯人員在系統中解鎖重設權限
     * Rule: 新密碼須至少 8 字元
     * Rule: 確認密碼須與新密碼一致
     * Rule: 密碼重設成功後帳號密碼更新
     */
    private void handleResetPassword(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        String phone = (String) body.get("phone");
        String newPassword = (String) body.get("new_password");
        String confirmPassword = (String) body.get("confirm_password");

        // Rule: 新密碼須至少 8 字元
        if (newPassword == null || newPassword.length() < 8) {
            JsonUtil.badRequest(resp, "新密碼須至少 8 字元"); return;
        }

        // Rule: 確認密碼須與新密碼一致
        if (!newPassword.equals(confirmPassword)) {
            JsonUtil.badRequest(resp, "確認密碼與新密碼不符"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT id, password_hash, password_reset_unlocked FROM users WHERE phone = ?");
            ps.setString(1, phone);
            ResultSet rs = ps.executeQuery();

            if (!rs.next()) {
                JsonUtil.badRequest(resp, "電話未綁定任何帳號"); return;
            }

            // Rule: 重設密碼前須由櫃檯人員在系統中解鎖重設權限
            boolean unlocked = rs.getBoolean("password_reset_unlocked");
            if (!unlocked) {
                JsonUtil.error(resp, 403, "尚未取得密碼重設授權，請聯繫門市"); return;
            }

            int userId = rs.getInt("id");

            // Rule: 新密碼不得與當前密碼相同
            String currentHash = rs.getString("password_hash");
            if (currentHash != null && currentHash.startsWith("$2b$")) {
                currentHash = "$2a$" + currentHash.substring(4);
            }
            if (currentHash != null && BCrypt.checkpw(newPassword, currentHash)) {
                JsonUtil.badRequest(resp, "新密碼不得與當前密碼相同"); return;
            }

            String hash = BCrypt.hashpw(newPassword, BCrypt.gensalt());
            long now = System.currentTimeMillis();

            PreparedStatement update = conn.prepareStatement(
                "UPDATE users SET password_hash = ?, password_reset_unlocked = false, updated_at = ? WHERE id = ?");
            update.setString(1, hash);
            update.setLong(2, now);
            update.setInt(3, userId);
            update.executeUpdate();

            JsonUtil.ok(resp, Map.of("message", "密碼重設成功"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, "伺服器錯誤: " + e.getMessage());
        }
    }

    /**
     * Feature: 首次改密碼
     * Rule: 新密碼不得與預設密碼相同
     * Rule: 新密碼須至少 8 字元
     * Rule: 確認密碼須與新密碼一致
     * Rule: 成功改密碼後 is_first_login 更新為 false
     */
    private void handleFirstChangePassword(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        HttpSession session = req.getSession(false);
        String sessionIdHeader = req.getHeader("X-Session-Id");
        if ((session == null || session.getAttribute("userId") == null) && sessionIdHeader != null) {
            session = com.pethaven.util.SessionStore.get(sessionIdHeader);
        }
        if (session == null || session.getAttribute("userId") == null) {
            JsonUtil.unauthorized(resp); return;
        }
        int userId = (int) session.getAttribute("userId");

        Map<String, Object> body = JsonUtil.readBody(req);
        String newPassword = (String) body.get("new_password");
        String confirmPassword = (String) body.get("confirm_password");

        // Rule: 新密碼須至少 8 字元，含大小寫字母與數字
        if (newPassword == null || newPassword.length() < 8) {
            JsonUtil.badRequest(resp, "新密碼須至少 8 字元"); return;
        }
        if (!newPassword.chars().anyMatch(Character::isUpperCase)
            || !newPassword.chars().anyMatch(Character::isLowerCase)
            || !newPassword.chars().anyMatch(Character::isDigit)) {
            JsonUtil.badRequest(resp, "新密碼須包含大寫字母、小寫字母與數字"); return;
        }

        // Rule: 確認密碼須與新密碼一致
        if (!newPassword.equals(confirmPassword)) {
            JsonUtil.badRequest(resp, "確認密碼與新密碼不符"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT password_hash, initial_password_hash FROM users WHERE id = ?");
            ps.setInt(1, userId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            String currentHash = rs.getString("password_hash");
            if (currentHash != null && currentHash.startsWith("$2b$")) {
                currentHash = "$2a$" + currentHash.substring(4);
            }

            // Rule: 新密碼不得與當前密碼相同
            if (currentHash != null && BCrypt.checkpw(newPassword, currentHash)) {
                JsonUtil.badRequest(resp, "新密碼不得與當前密碼相同"); return;
            }

            String initialHash = rs.getString("initial_password_hash");
            if (initialHash != null && initialHash.startsWith("$2b$")) {
                initialHash = "$2a$" + initialHash.substring(4);
            }

            // Rule: 新密碼不得與預設密碼相同
            if (initialHash != null && BCrypt.checkpw(newPassword, initialHash)) {
                JsonUtil.badRequest(resp, "新密碼不得與預設密碼相同"); return;
            }

            String hash = BCrypt.hashpw(newPassword, BCrypt.gensalt());
            long now = System.currentTimeMillis();

            PreparedStatement update = conn.prepareStatement(
                "UPDATE users SET password_hash = ?, is_first_login = false, initial_password_hash = null, updated_at = ? WHERE id = ?");
            update.setString(1, hash);
            update.setLong(2, now);
            update.setInt(3, userId);
            update.executeUpdate();

            JsonUtil.ok(resp, Map.of("message", "密碼修改成功", "isFirstLogin", false));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, "伺服器錯誤: " + e.getMessage());
        }
    }

    /**
     * Feature: 建立新客戶
     * Rule: 由櫃檯建立的客戶須以手機號碼完成首次帳號設定後才可登入
     * Rule: 帳號已完成設定（account_status 為「啟用」），不可再次執行首次帳號設定
     * Rule: username 格式不符（含非英數字字元），首次帳號設定失敗
     * Rule: 密碼少於 8 字元，首次帳號設定失敗
     * Rule: 確認密碼與密碼不一致，首次帳號設定失敗
     */
    private void handleSetupAccount(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        String phone = (String) body.get("phone");
        String username = (String) body.get("username");
        String password = (String) body.get("password");
        String confirmPassword = (String) body.get("confirm_password");

        if (phone == null || phone.isBlank()) {
            JsonUtil.badRequest(resp, "電話不可為空"); return;
        }
        if (username == null || !ACCOUNT_PATTERN.matcher(username).matches()) {
            JsonUtil.badRequest(resp, "帳號須為 4–20 字元英數字"); return;
        }
        if (password == null || password.length() < 8) {
            JsonUtil.badRequest(resp, "密碼須至少 8 字元"); return;
        }
        if (!password.equals(confirmPassword)) {
            JsonUtil.badRequest(resp, "確認密碼與密碼不符"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT id, account_status, role, name FROM users WHERE phone = ?");
            ps.setString(1, phone);
            ResultSet rs = ps.executeQuery();

            if (!rs.next()) {
                JsonUtil.badRequest(resp, "手機號碼不存在於系統"); return;
            }

            // Rule: 帳號已完成設定（account_status 不為「未啟用」），不可再次執行
            String accountStatus = rs.getString("account_status");
            if (!"未啟用".equals(accountStatus)) {
                JsonUtil.badRequest(resp, "帳號已完成設定，不可重複執行"); return;
            }

            int userId = rs.getInt("id");
            String userRole = rs.getString("role");
            String userName = rs.getString("name");

            // Check username uniqueness
            PreparedStatement checkAccount = conn.prepareStatement("SELECT id FROM users WHERE account = ?");
            checkAccount.setString(1, username);
            if (checkAccount.executeQuery().next()) {
                JsonUtil.badRequest(resp, "帳號已被使用"); return;
            }

            String hash = BCrypt.hashpw(password, BCrypt.gensalt());
            long now = System.currentTimeMillis();
            PreparedStatement update = conn.prepareStatement(
                "UPDATE users SET account = ?, password_hash = ?, account_status = '啟用', updated_at = ? WHERE id = ?");
            update.setString(1, username);
            update.setString(2, hash);
            update.setLong(3, now);
            update.setInt(4, userId);
            update.executeUpdate();

            // Auto-login: create session so frontend can go directly to dashboard
            HttpSession session = req.getSession(true);
            session.setAttribute("userId", userId);
            session.setAttribute("role", userRole);
            session.setAttribute("name", userName);
            String sessionToken = session.getId();
            com.pethaven.util.SessionStore.put(sessionToken, session);

            // 依角色決定登入後落地頁
            String redirectTo;
            switch (userRole) {
                case "Front Desk":    redirectTo = "frontdesk"; break;
                case "Groomer":       redirectTo = "groomer"; break;
                case "Administrator": redirectTo = "admin"; break;
                default:              redirectTo = "member"; break;
            }

            Map<String, Object> setupResult = new HashMap<>();
            setupResult.put("userId", userId);
            setupResult.put("name", userName);
            setupResult.put("role", userRole);
            setupResult.put("isFirstLogin", true);
            setupResult.put("sessionToken", sessionToken);
            setupResult.put("redirectTo", redirectTo);
            setupResult.put("message", "帳號設定成功");
            JsonUtil.ok(resp, setupResult);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, "伺服器錯誤: " + e.getMessage());
        }
    }
}
