package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.sql.*;
import java.util.*;

/**
 * Feature: 標記服務完成
 * spec/features/標記服務完成.feature
 *
 * Rule: 美容師可將「待服務」的服務項目更新為「進行中」
 * Rule: 美容師可將「進行中」的服務項目更新為「已完成」
 * Rule: 所有服務項目皆達到「已完成」時，預約狀態自動更新為「服務完成_待交付」
 * Rule: 非美容師不可更新服務項目狀態
 */
public class ServiceItemServlet extends HttpServlet {

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");

        // Rule: 非美容師不可更新服務項目狀態
        if (!"Groomer".equals(role)) {
            JsonUtil.error(resp, 403, "僅美容師可更新服務項目狀態"); return;
        }

        String path = req.getPathInfo();
        if (path == null || !path.matches("/\\d+")) {
            JsonUtil.error(resp, 404, "路徑不存在"); return;
        }
        int itemId = Integer.parseInt(path.substring(1));
        updateItemStatus(req, resp, itemId);
    }

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String path = req.getPathInfo();
        if (path != null && path.matches("/\\d+")) {
            getItem(resp, Integer.parseInt(path.substring(1)));
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    private void updateItemStatus(HttpServletRequest req, HttpServletResponse resp, int itemId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        String newStatus = (String) body.get("item_status");

        if (newStatus == null) {
            JsonUtil.badRequest(resp, "item_status 為必填"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT asi.*, a.status as appt_status FROM appointment_service_items asi " +
                "JOIN appointments a ON asi.appointment_id = a.id WHERE asi.id = ?");
            ps.setInt(1, itemId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            String currentStatus = rs.getString("item_status");
            int apptId = rs.getInt("appointment_id");

            // Validate status transitions: 待服務 → 進行中 → 已完成
            // 已取消 is set automatically, no user action
            boolean validTransition = switch (currentStatus) {
                case "待服務"  -> "進行中".equals(newStatus);
                case "進行中"  -> "已完成".equals(newStatus);
                default        -> false;
            };

            if (!validTransition) {
                JsonUtil.badRequest(resp, "狀態轉換不合法：" + currentStatus + " → " + newStatus); return;
            }

            conn.setAutoCommit(false);
            try {
                // Update item status
                PreparedStatement update = conn.prepareStatement(
                    "UPDATE appointment_service_items SET item_status = ? WHERE id = ?");
                update.setString(1, newStatus);
                update.setInt(2, itemId);
                update.executeUpdate();

                // Rule: 所有服務項目皆達到「已完成」時，預約狀態自動更新為「服務完成_待交付」
                if ("已完成".equals(newStatus)) {
                    PreparedStatement checkAll = conn.prepareStatement(
                        "SELECT COUNT(*) FROM appointment_service_items " +
                        "WHERE appointment_id = ? AND item_status != '已完成' AND item_status != '已取消'");
                    checkAll.setInt(1, apptId);
                    ResultSet checkRs = checkAll.executeQuery();
                    if (checkRs.next() && checkRs.getInt(1) == 0) {
                        PreparedStatement updateAppt = conn.prepareStatement(
                            "UPDATE appointments SET status = '服務完成_待交付', updated_at = ? WHERE id = ?");
                        updateAppt.setLong(1, System.currentTimeMillis());
                        updateAppt.setInt(2, apptId);
                        updateAppt.executeUpdate();
                    }
                }

                conn.commit();
                JsonUtil.ok(resp, Map.of("itemId", itemId, "itemStatus", newStatus, "appointmentId", apptId));
            } catch (Exception e) {
                conn.rollback();
                throw e;
            } finally {
                conn.setAutoCommit(true);
            }
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void getItem(HttpServletResponse resp, int itemId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT asi.*, s.name as service_name, s.price FROM appointment_service_items asi " +
                "JOIN services s ON asi.service_id = s.id WHERE asi.id = ?");
            ps.setInt(1, itemId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }
            Map<String, Object> m = new HashMap<>();
            m.put("id", rs.getInt("id"));
            m.put("appointmentId", rs.getInt("appointment_id"));
            m.put("serviceId", rs.getInt("service_id"));
            m.put("serviceName", rs.getString("service_name"));
            m.put("price", rs.getInt("price"));
            m.put("itemStatus", rs.getString("item_status"));
            m.put("startAt", rs.getObject("start_at"));
            m.put("endAt", rs.getObject("end_at"));
            JsonUtil.ok(resp, m);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }
}
