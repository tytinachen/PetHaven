package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;
import org.mindrot.jbcrypt.BCrypt;

import java.io.IOException;
import java.sql.*;
import java.util.*;
import java.util.regex.Pattern;

/**
 * Feature: 建立新客戶, 管理員工帳號, 顧客查詢
 * spec/features/建立新客戶.feature
 * spec/features/管理員工帳號.feature
 * spec/features/顧客查詢.feature
 */
public class UserServlet extends HttpServlet {

    private static final Pattern PHONE_PATTERN = Pattern.compile("^09\\d{8}$");
    private static final Pattern ACCOUNT_PATTERN = Pattern.compile("^[a-zA-Z0-9]{4,20}$");

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        String path = req.getPathInfo();
        if (path == null) path = "";

        switch (path) {
            case "/search" -> handleSearch(req, resp, role);
            default -> {
                // GET /api/users -> list users (admin/front-desk)
                if (!List.of("Administrator", "Front Desk").contains(role)) {
                    JsonUtil.error(resp, 403, "無權限"); return;
                }
                listUsers(req, resp);
            }
        }
    }

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        String path = req.getPathInfo();
        if (path == null) path = "";

        switch (path) {
            case "/new-customer" -> handleNewCustomer(req, resp, role);
            case "/staff"        -> handleCreateStaff(req, resp, role);
            default -> JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        String path = req.getPathInfo();
        if (path == null) path = "";

        if (path.matches("/\\d+/status")) {
            handleUpdateStatus(req, resp, role, path);
        } else if (path.matches("/\\d+/role")) {
            handleUpdateRole(req, resp, role, path);
        } else if (path.matches("/\\d+/unlock-reset")) {
            handleUnlockReset(req, resp, role, path);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    private void listUsers(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        // 支援 query / role 篩選，並排除 Administrator（管理員不在帳號管理列表中）
        String q       = req.getParameter("q");
        String roleArg = req.getParameter("role");
        String dbRole  = mapRole(roleArg);

        // 帳號與權限頁僅管理員工帳號（前台 + 美容師），排除管理員與會員
        StringBuilder sql = new StringBuilder(
            "SELECT id, name, account, phone, role, account_status, is_first_login, password_reset_unlocked, created_at " +
            "FROM users WHERE role IN ('Front Desk', 'Groomer')");
        List<Object> params = new ArrayList<>();

        if (dbRole != null && ("Front Desk".equals(dbRole) || "Groomer".equals(dbRole))) {
            sql.append(" AND role = ?");
            params.add(dbRole);
        }
        if (q != null && !q.isBlank()) {
            sql.append(" AND (name ILIKE ? OR phone LIKE ? OR account ILIKE ?)");
            String like = "%" + q + "%";
            params.add(like); params.add(like); params.add(like);
        }
        sql.append(" ORDER BY created_at DESC");

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(sql.toString());
            for (int i = 0; i < params.size(); i++) ps.setObject(i + 1, params.get(i));
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) list.add(rowToMap(rs));
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 顧客查詢
     * Rule: 姓名查詢至少 1 字元，電話與帳號查詢至少 2 字元
     * Rule: 可依姓名、電話、帳號查詢顧客
     * Rule: 非櫃檯人員及管理員不可執行顧客查詢
     */
    private void handleSearch(HttpServletRequest req, HttpServletResponse resp, String role) throws IOException {
        // Rule: 非櫃檯人員及管理員不可執行顧客查詢
        if (!List.of("Front Desk", "Administrator").contains(role)) {
            JsonUtil.error(resp, 403, "無權限"); return;
        }

        String query = req.getParameter("q");

        // 空字串不允許
        if (query == null || query.isEmpty()) {
            JsonUtil.badRequest(resp, "查詢字串不可為空"); return;
        }

        String nameLike = "%" + query + "%";
        // 電話與帳號需至少 2 字元才比對，避免回傳過多無意義結果
        String fieldLike = query.length() >= 2 ? nameLike : null;

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps;
            if (fieldLike != null) {
                // 姓名、電話、帳號全部比對
                ps = conn.prepareStatement(
                    "SELECT id, name, account, phone, role, account_status FROM users " +
                    "WHERE role = 'Member' AND (name ILIKE ? OR phone LIKE ? OR account ILIKE ?)");
                ps.setString(1, nameLike);
                ps.setString(2, fieldLike);
                ps.setString(3, fieldLike);
            } else {
                // 僅比對姓名（單字元查詢）
                ps = conn.prepareStatement(
                    "SELECT id, name, account, phone, role, account_status FROM users " +
                    "WHERE role = 'Member' AND name ILIKE ?");
                ps.setString(1, nameLike);
            }
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("id", rs.getInt("id"));
                m.put("name", rs.getString("name"));
                m.put("account", rs.getString("account"));
                m.put("phone", rs.getString("phone"));
                m.put("accountStatus", rs.getString("account_status"));
                list.add(m);
            }
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 建立新客戶
     * Rule: 建立新客戶至少須提供手機號碼
     * Rule: 手機號碼須為台灣手機格式（09開頭，共10碼）
     * Rule: 電話不可重複綁定不同帳號
     * Rule: 非櫃檯人員不可建立新客戶
     * Rule: 建立後帳號狀態為「未啟用」，待客戶完成首次帳號設定後轉為「啟用」
     */
    private void handleNewCustomer(HttpServletRequest req, HttpServletResponse resp, String role) throws IOException {
        // Rule: 非櫃檯人員不可建立新客戶
        if (!"Front Desk".equals(role)) {
            JsonUtil.error(resp, 403, "僅櫃檯人員可建立新客戶"); return;
        }

        Map<String, Object> body = JsonUtil.readBody(req);
        String phone = (String) body.get("phone");
        String name = body.containsKey("name") ? (String) body.get("name") : "客戶";

        // Rule: 至少須提供手機號碼
        if (phone == null || phone.isBlank()) {
            JsonUtil.badRequest(resp, "電話不可為空"); return;
        }

        // Rule: 手機號碼須為台灣手機格式
        if (!PHONE_PATTERN.matcher(phone).matches()) {
            JsonUtil.badRequest(resp, "手機號碼須為台灣手機格式（09開頭，共10碼）"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // Rule: 電話不可重複
            PreparedStatement check = conn.prepareStatement("SELECT id FROM users WHERE phone = ?");
            check.setString(1, phone);
            if (check.executeQuery().next()) {
                JsonUtil.badRequest(resp, "電話已被其他帳號使用"); return;
            }

            long now = System.currentTimeMillis();
            PreparedStatement insert = conn.prepareStatement(
                "INSERT INTO users (name, account, password_hash, phone, role, account_status, is_first_login, password_reset_unlocked, created_at, updated_at) " +
                "VALUES (?, null, null, ?, 'Member', '未啟用', false, false, ?, ?)",
                Statement.RETURN_GENERATED_KEYS);
            insert.setString(1, name);
            insert.setString(2, phone);
            insert.setLong(3, now);
            insert.setLong(4, now);
            insert.executeUpdate();

            ResultSet keys = insert.getGeneratedKeys();
            keys.next();
            JsonUtil.created(resp, Map.of("userId", keys.getInt(1), "phone", phone, "name", name));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 管理員工帳號（快速建立）
     *
     * Rule: 管理員可新增員工帳號，角色限定為 Front Desk 或 Groomer，不可建立 Administrator
     * Rule: 只需填寫姓名 + 角色 + 電話
     * Rule: 系統自動分配帳號（fd/gr + 4 位流水號），預設密碼為「PetHaven + 職稱大寫(FD/GR) + 手機末 3 碼」
     *       （例：PetHavenFD001、PetHavenGR235；符合 ≥ 8 字元、含大小寫字母與數字的密碼規則）
     * Rule: 新建員工帳號 is_first_login = true，首次登入必須立即修改密碼
     * Rule: 員工首次改密碼時，新密碼不可與預設密碼相同，且須符合密碼規則
     * Rule: 電話須為台灣手機格式且唯一
     */
    private void handleCreateStaff(HttpServletRequest req, HttpServletResponse resp, String role) throws IOException {
        // Rule: 非管理員不可管理員工帳號
        if (!"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅管理員可管理員工帳號"); return;
        }

        Map<String, Object> body = JsonUtil.readBody(req);
        String staffRole = (String) body.get("role");
        String phone = (String) body.get("phone");
        String nameVal = (String) body.get("name");

        // Rule: 姓名必填
        if (nameVal == null || nameVal.isBlank()) {
            JsonUtil.badRequest(resp, "姓名不可為空"); return;
        }

        // Rule: 角色僅可為 Front Desk / Groomer
        String dbRole = mapRole(staffRole);
        if (dbRole == null || "Administrator".equals(dbRole) || "Member".equals(dbRole)) {
            JsonUtil.badRequest(resp, "角色不合法，只能是櫃檯人員或美容師"); return;
        }

        // Rule: 電話須為台灣手機格式
        if (phone == null || !PHONE_PATTERN.matcher(phone).matches()) {
            JsonUtil.badRequest(resp, "手機號碼須為台灣手機格式（09開頭，共10碼）"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // Rule: 電話唯一
            PreparedStatement check = conn.prepareStatement("SELECT id FROM users WHERE phone = ?");
            check.setString(1, phone);
            if (check.executeQuery().next()) {
                JsonUtil.badRequest(resp, "電話已被其他帳號使用"); return;
            }

            // 系統自動分配帳號：依角色給前綴（fd/gr）+ 4 位流水號（從同前綴最大號 + 1 起算）
            String prefix = "Front Desk".equals(dbRole) ? "fd" : "gr";
            PreparedStatement nextPs = conn.prepareStatement(
                "SELECT account FROM users WHERE account LIKE ? ORDER BY account DESC LIMIT 1");
            nextPs.setString(1, prefix + "%");
            ResultSet nextRs = nextPs.executeQuery();
            int nextNum = 1;
            if (nextRs.next()) {
                String last = nextRs.getString("account");
                try {
                    nextNum = Integer.parseInt(last.substring(prefix.length())) + 1;
                } catch (NumberFormatException ignore) { /* keep nextNum = 1 */ }
            }
            String generatedAccount = String.format("%s%04d", prefix, nextNum);

            // 預設密碼 = "PetHaven" + 職稱大寫(FD/GR) + 手機末 3 碼
            //   例：phone=0911100001 → PetHavenFD001、PetHavenGR235
            //   完整符合系統密碼規則：≥ 8 字元、含大小寫字母與數字
            String roleUpper  = "Front Desk".equals(dbRole) ? "FD" : "GR";
            String phoneTail3 = phone.substring(phone.length() - 3);
            String defaultPassword = "PetHaven" + roleUpper + phoneTail3;
            String initialHash = BCrypt.hashpw(defaultPassword, BCrypt.gensalt());
            long now = System.currentTimeMillis();
            PreparedStatement insert = conn.prepareStatement(
                "INSERT INTO users (name, account, password_hash, initial_password_hash, phone, role, account_status, is_first_login, password_reset_unlocked, created_at, updated_at) " +
                "VALUES (?, ?, ?, ?, ?, ?, '啟用', true, false, ?, ?)",
                Statement.RETURN_GENERATED_KEYS);
            insert.setString(1, nameVal);
            insert.setString(2, generatedAccount);
            insert.setString(3, initialHash);
            insert.setString(4, initialHash);
            insert.setString(5, phone);
            insert.setString(6, dbRole);
            insert.setLong(7, now);
            insert.setLong(8, now);
            insert.executeUpdate();

            ResultSet keys = insert.getGeneratedKeys();
            keys.next();
            JsonUtil.created(resp, Map.of(
                "userId", keys.getInt(1),
                "phone", phone,
                "role", dbRole,
                "name", nameVal,
                "account", generatedAccount,
                "defaultPassword", defaultPassword,
                "accountStatus", "啟用",
                "message", "員工帳號已建立。帳號：" + generatedAccount
                    + "；預設密碼：" + defaultPassword
                    + "（PetHaven + 職稱 + 手機末 3 碼），首次登入會被強制改密碼。"
            ));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 管理員工帳號
     * Rule: 管理員可停用員工帳號
     * Rule: 管理員可重新啟用已停用的員工帳號
     */
    private void handleUpdateStatus(HttpServletRequest req, HttpServletResponse resp, String role, String path) throws IOException {
        if (!"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅管理員可管理員工帳號"); return;
        }

        int userId = extractId(path);
        Map<String, Object> body = JsonUtil.readBody(req);
        String status = (String) body.get("status");

        if (!"啟用".equals(status) && !"停用".equals(status)) {
            JsonUtil.badRequest(resp, "狀態只能是「啟用」或「停用」"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // 「未啟用」帳號須透過首次帳號設定流程啟用，不可由管理員直接改為「啟用」
            PreparedStatement checkPs = conn.prepareStatement(
                "SELECT account_status FROM users WHERE id = ?");
            checkPs.setInt(1, userId);
            ResultSet checkRs = checkPs.executeQuery();
            if (!checkRs.next()) { JsonUtil.notFound(resp); return; }
            if ("未啟用".equals(checkRs.getString("account_status")) && "啟用".equals(status)) {
                JsonUtil.error(resp, 400, "「未啟用」帳號須由客戶透過首次帳號設定流程啟用"); return;
            }

            long now = System.currentTimeMillis();
            PreparedStatement ps = conn.prepareStatement(
                "UPDATE users SET account_status = ?, updated_at = ? WHERE id = ? RETURNING id, account, account_status");
            ps.setString(1, status);
            ps.setLong(2, now);
            ps.setInt(3, userId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            // Audit log
            insertAuditLog(conn, (int) (int) req.getAttribute("userId"),
                "停用帳號", "users", userId,
                "{\"account_status\":\"" + (status.equals("停用") ? "啟用" : "停用") + "\"}",
                "{\"account_status\":\"" + status + "\"}");

            JsonUtil.ok(resp, Map.of("userId", userId, "status", status));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 管理員工帳號
     * Rule: 管理員可進行員工角色異動
     */
    private void handleUpdateRole(HttpServletRequest req, HttpServletResponse resp, String role, String path) throws IOException {
        if (!"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅管理員可管理員工帳號"); return;
        }

        int userId = extractId(path);
        Map<String, Object> body = JsonUtil.readBody(req);
        String newRole = (String) body.get("role");

        String dbRole = mapRole(newRole);
        if (dbRole == null || "Administrator".equals(dbRole)) {
            JsonUtil.badRequest(resp, "角色不合法"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement getOld = conn.prepareStatement("SELECT role FROM users WHERE id = ?");
            getOld.setInt(1, userId);
            ResultSet oldRs = getOld.executeQuery();
            if (!oldRs.next()) { JsonUtil.notFound(resp); return; }
            String oldRole = oldRs.getString("role");

            long now = System.currentTimeMillis();
            PreparedStatement ps = conn.prepareStatement(
                "UPDATE users SET role = ?, updated_at = ? WHERE id = ?");
            ps.setString(1, dbRole);
            ps.setLong(2, now);
            ps.setInt(3, userId);
            ps.executeUpdate();

            insertAuditLog(conn, (int) (int) req.getAttribute("userId"),
                "角色異動", "users", userId,
                "{\"role\":\"" + oldRole + "\"}",
                "{\"role\":\"" + dbRole + "\"}");

            JsonUtil.ok(resp, Map.of("userId", userId, "role", dbRole));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 忘記密碼 - 前台解鎖重設
     */
    private void handleUnlockReset(HttpServletRequest req, HttpServletResponse resp, String role, String path) throws IOException {
        if (!"Front Desk".equals(role) && !"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "無權限"); return;
        }

        int userId = extractId(path);
        try (Connection conn = DatabasePool.getConnection()) {
            long now = System.currentTimeMillis();
            PreparedStatement ps = conn.prepareStatement(
                "UPDATE users SET password_reset_unlocked = true, updated_at = ? WHERE id = ?");
            ps.setLong(1, now);
            ps.setInt(2, userId);
            int rows = ps.executeUpdate();
            if (rows == 0) { JsonUtil.notFound(resp); return; }
            JsonUtil.ok(resp, Map.of("message", "密碼重設已解鎖"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private String mapRole(String role) {
        if (role == null) return null;
        return switch (role) {
            case "Front Desk", "櫃檯人員", "front_desk" -> "Front Desk";
            case "Groomer", "美容師", "groomer"         -> "Groomer";
            case "Administrator", "管理員", "admin"     -> "Administrator";
            case "Member", "會員", "member"             -> "Member";
            default -> null;
        };
    }

    private int extractId(String path) {
        String[] parts = path.split("/");
        return Integer.parseInt(parts[1]);
    }

    private Map<String, Object> rowToMap(ResultSet rs) throws SQLException {
        Map<String, Object> m = new HashMap<>();
        m.put("id", rs.getInt("id"));
        m.put("name", rs.getString("name"));
        m.put("account", rs.getString("account"));
        m.put("phone", rs.getString("phone"));
        m.put("role", rs.getString("role"));
        m.put("accountStatus", rs.getString("account_status"));
        m.put("isFirstLogin", rs.getBoolean("is_first_login"));
        m.put("passwordResetUnlocked", rs.getBoolean("password_reset_unlocked"));
        return m;
    }

    static void insertAuditLog(Connection conn, int operatorId, String actionType, String targetType, int targetId,
                                String beforeJson, String afterJson) throws SQLException {
        PreparedStatement ps = conn.prepareStatement(
            "INSERT INTO audit_logs (operator_user_id, action_type, target_type, target_id, before_json, after_json, created_at) " +
            "VALUES (?, ?, ?, ?, ?, ?, ?)");
        ps.setInt(1, operatorId);
        ps.setString(2, actionType);
        ps.setString(3, targetType);
        ps.setInt(4, targetId);
        ps.setString(5, beforeJson);
        ps.setString(6, afterJson);
        ps.setLong(7, System.currentTimeMillis());
        ps.executeUpdate();
    }
}
