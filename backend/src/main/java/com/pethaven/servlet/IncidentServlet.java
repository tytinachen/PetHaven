package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.sql.*;
import java.util.*;

/**
 * Feature: 提交異常回報, 確認異常回報
 * spec/features/提交異常回報.feature
 * spec/features/確認異常回報.feature
 *
 * Rule: 美容師可提交異常回報，須填寫描述與嚴重程度
 * Rule: 異常回報內容不可為空
 * Rule: 嚴重程度須為合法值（輕微 / 中度 / 嚴重）
 * Rule: 訪客不可提交異常回報
 * Rule: 會員不可提交異常回報
 * Rule: 若特殊需求未完整達成，須提交異常回報
 * Rule: 櫃檯人員可將未確認的異常回報標記為已確認
 * Rule: 已確認的異常回報不可重複確認
 * Rule: 非櫃檯人員不可確認異常回報
 */
public class IncidentServlet extends HttpServlet {

    private static final Set<String> VALID_SEVERITIES = Set.of("輕微", "中度", "嚴重");

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");

        // Rule: 訪客不可提交異常回報
        // Rule: 會員不可提交異常回報
        if (!"Groomer".equals(role) && !"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅美容師可提交異常回報"); return;
        }

        createIncident(req, resp, userId);
    }

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String path = req.getPathInfo();
        if (path == null || path.equals("/")) {
            listIncidents(req, resp);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");

        // Rule: 非櫃檯人員不可確認異常回報
        if (!"Front Desk".equals(role) && !"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅櫃檯人員可確認異常回報"); return;
        }

        String path = req.getPathInfo();
        if (path != null && path.matches("/\\d+/acknowledge")) {
            int incidentId = Integer.parseInt(path.split("/")[1]);
            acknowledgeIncident(resp, incidentId);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    private void createIncident(HttpServletRequest req, HttpServletResponse resp, int groomerId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        Object apptIdObj = body.get("appointment_id");
        String content = (String) body.get("content");
        String severity = (String) body.get("severity");

        if (apptIdObj == null) { JsonUtil.badRequest(resp, "appointment_id 為必填"); return; }

        // Rule: 異常回報內容不可為空
        if (content == null || content.isBlank()) {
            JsonUtil.badRequest(resp, "異常回報內容不可為空"); return;
        }

        // Rule: 嚴重程度須為合法值（輕微 / 中度 / 嚴重）
        if (severity == null || !VALID_SEVERITIES.contains(severity)) {
            JsonUtil.badRequest(resp, "嚴重程度須為：輕微 / 中度 / 嚴重"); return;
        }

        int apptId = Integer.parseInt(apptIdObj.toString());

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement apptPs = conn.prepareStatement("SELECT id FROM appointments WHERE id = ?");
            apptPs.setInt(1, apptId);
            if (!apptPs.executeQuery().next()) { JsonUtil.notFound(resp); return; }

            PreparedStatement ps = conn.prepareStatement(
                "INSERT INTO incident_reports (appointment_id, groomer_user_id, severity, content, acknowledged_by_front_desk, created_at) " +
                "VALUES (?, ?, ?, ?, false, ?)", Statement.RETURN_GENERATED_KEYS);
            ps.setInt(1, apptId);
            ps.setInt(2, groomerId);
            ps.setString(3, severity);
            ps.setString(4, content);
            ps.setLong(5, System.currentTimeMillis());
            ps.executeUpdate();

            ResultSet keys = ps.getGeneratedKeys();
            keys.next();
            JsonUtil.created(resp, Map.of(
                "incidentId", keys.getInt(1),
                "appointmentId", apptId,
                "severity", severity,
                "content", content
            ));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void listIncidents(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String apptParam = req.getParameter("appointment_id");
        String statusParam = req.getParameter("status"); // "未確認" / "已確認"
        // 連 appointment / member / pet 表，回傳預約編號、會員、寵物欄位給前台使用
        String baseSql =
            "SELECT ir.*, u.name AS groomer_name, " +
            "       a.appointment_no, a.booking_type, " +
            "       m.name AS member_name, p.name AS pet_name, p.pet_type " +
            "FROM incident_reports ir " +
            "JOIN users u ON ir.groomer_user_id = u.id " +
            "JOIN appointments a ON ir.appointment_id = a.id " +
            "JOIN users m ON a.member_user_id = m.id " +
            "JOIN pets  p ON a.pet_id = p.id ";
        try (Connection conn = DatabasePool.getConnection()) {
            List<String> conds = new ArrayList<>();
            List<Object> params = new ArrayList<>();
            if (apptParam != null) {
                conds.add("ir.appointment_id = ?");
                params.add(Integer.parseInt(apptParam));
            }
            if ("未確認".equals(statusParam)) {
                conds.add("ir.acknowledged_by_front_desk = false");
            } else if ("已確認".equals(statusParam)) {
                conds.add("ir.acknowledged_by_front_desk = true");
            }
            String sql = baseSql + (conds.isEmpty() ? "" : "WHERE " + String.join(" AND ", conds) + " ")
                + "ORDER BY ir.created_at DESC";
            PreparedStatement ps = conn.prepareStatement(sql);
            for (int i = 0; i < params.size(); i++) ps.setObject(i+1, params.get(i));
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("id", rs.getInt("id"));
                m.put("appointmentId", rs.getInt("appointment_id"));
                m.put("appointmentNo", rs.getString("appointment_no"));
                m.put("bookingType",   rs.getString("booking_type"));
                m.put("memberName",    rs.getString("member_name"));
                m.put("petName",       rs.getString("pet_name"));
                m.put("petType",       rs.getString("pet_type"));
                m.put("groomerName",   rs.getString("groomer_name"));
                m.put("severity",      rs.getString("severity"));
                m.put("content",       rs.getString("content"));
                m.put("acknowledgedByFrontDesk", rs.getBoolean("acknowledged_by_front_desk"));
                m.put("createdAt",     rs.getLong("created_at"));
                list.add(m);
            }
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 確認異常回報
     * Rule: 櫃檯人員可將未確認的異常回報標記為已確認
     * Rule: 已確認的異常回報不可重複確認
     */
    private void acknowledgeIncident(HttpServletResponse resp, int incidentId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT acknowledged_by_front_desk FROM incident_reports WHERE id = ?");
            ps.setInt(1, incidentId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            // Rule: 已確認的異常回報不可重複確認
            if (rs.getBoolean("acknowledged_by_front_desk")) {
                JsonUtil.badRequest(resp, "異常回報已確認，不可重複確認"); return;
            }

            PreparedStatement update = conn.prepareStatement(
                "UPDATE incident_reports SET acknowledged_by_front_desk = true WHERE id = ?");
            update.setInt(1, incidentId);
            update.executeUpdate();

            JsonUtil.ok(resp, Map.of("incidentId", incidentId, "acknowledgedByFrontDesk", true));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }
}
