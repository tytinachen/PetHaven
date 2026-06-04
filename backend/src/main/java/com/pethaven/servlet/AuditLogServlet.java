package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.sql.*;
import java.util.*;

/**
 * Feature: Audit Logs
 * Administrators can view audit logs
 */
public class AuditLogServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");

        if (!"Administrator".equals(role) && !"Front Desk".equals(role)) {
            JsonUtil.error(resp, 403, "無權限"); return;
        }

        String targetType  = req.getParameter("target_type");   // 單一 target_type（舊行為）
        String targetTypes = req.getParameter("target_types");  // 逗號分隔多個 target_type（依「業務領域」用）
        String targetId    = req.getParameter("target_id");
        String actionType  = req.getParameter("action_type");
        String actionTypes = req.getParameter("action_types");  // 逗號分隔多個 action_type（用於組合分類如「客戶確認流程」）

        // 範疇：依操作者角色分「internal」（內部員工：Administrator / Front Desk / Groomer）
        //   或「customer」（會員自助操作：Member）
        String scope = req.getParameter("scope");

        try (Connection conn = DatabasePool.getConnection()) {
            StringBuilder sql = new StringBuilder(
                "SELECT al.*, u.name as operator_name, u.role as operator_role FROM audit_logs al " +
                "JOIN users u ON al.operator_user_id = u.id WHERE 1=1");
            List<Object> params = new ArrayList<>();

            if (targetType != null) { sql.append(" AND al.target_type = ?"); params.add(targetType); }
            if (targetTypes != null && !targetTypes.isBlank()) {
                String[] arr = targetTypes.split(",");
                StringBuilder placeholders = new StringBuilder();
                for (int i = 0; i < arr.length; i++) {
                    if (arr[i].isBlank()) continue;
                    if (placeholders.length() > 0) placeholders.append(",");
                    placeholders.append("?");
                    params.add(arr[i].trim());
                }
                if (placeholders.length() > 0) {
                    sql.append(" AND al.target_type IN (").append(placeholders).append(")");
                }
            }
            if (targetId != null)   { sql.append(" AND al.target_id = ?");   params.add(Integer.parseInt(targetId)); }
            if (actionType != null) { sql.append(" AND al.action_type = ?"); params.add(actionType); }
            if (actionTypes != null && !actionTypes.isBlank()) {
                String[] arr = actionTypes.split(",");
                StringBuilder placeholders = new StringBuilder();
                for (int i = 0; i < arr.length; i++) {
                    if (arr[i].isBlank()) continue;
                    if (placeholders.length() > 0) placeholders.append(",");
                    placeholders.append("?");
                    params.add(arr[i].trim());
                }
                if (placeholders.length() > 0) {
                    sql.append(" AND al.action_type IN (").append(placeholders).append(")");
                }
            }
            if ("internal".equals(scope)) {
                sql.append(" AND u.role IN ('Administrator', 'Front Desk', 'Groomer')");
            } else if ("customer".equals(scope)) {
                sql.append(" AND u.role = 'Member'");
            }

            sql.append(" ORDER BY al.created_at DESC LIMIT 200");

            PreparedStatement ps = conn.prepareStatement(sql.toString());
            for (int i = 0; i < params.size(); i++) ps.setObject(i + 1, params.get(i));

            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("id", rs.getInt("id"));
                m.put("operatorUserId", rs.getInt("operator_user_id"));
                m.put("operatorName", rs.getString("operator_name"));
                m.put("operatorRole", rs.getString("operator_role"));
                m.put("actionType", rs.getString("action_type"));
                m.put("targetType", rs.getString("target_type"));
                m.put("targetId", rs.getInt("target_id"));
                m.put("beforeJson", rs.getString("before_json"));
                m.put("afterJson", rs.getString("after_json"));
                m.put("createdAt", rs.getLong("created_at"));
                list.add(m);
            }
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }
}
