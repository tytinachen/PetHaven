package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.sql.*;
import java.util.*;

/**
 * Feature: 提交諮詢, 回覆諮詢
 * spec/features/提交諮詢.feature
 * spec/features/回覆諮詢.feature
 *
 * Rule: 會員可提交諮詢訊息
 * Rule: 諮詢內容不可為空
 * Rule: 訪客不可提交諮詢
 * Rule: 美容師不可提交諮詢
 * Rule: 櫃檯人員可回覆未回覆的諮詢
 * Rule: 回覆內容不可為空
 * Rule: 非櫃檯人員不可回覆諮詢
 */
public class ConsultationServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        String statusFilter = req.getParameter("status");

        listConsultations(resp, role, userId, statusFilter);
    }

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        String path = req.getPathInfo();

        if (path != null && path.matches("/\\d+/reply")) {
            int consultationId = Integer.parseInt(path.split("/")[1]);
            replyConsultation(req, resp, consultationId, role, userId);
        } else {
            submitConsultation(req, resp, role, userId);
        }
    }

    /**
     * Feature: 提交諮詢
     * Rule: 會員可提交諮詢訊息
     * Rule: 諮詢內容不可為空
     * Rule: 訪客不可提交諮詢
     * Rule: 美容師不可提交諮詢
     */
    private void submitConsultation(HttpServletRequest req, HttpServletResponse resp, String role, int userId) throws IOException {
        // Rule: 訪客不可提交諮詢 (handled by AuthFilter)
        // Rule: 美容師不可提交諮詢
        if ("Groomer".equals(role)) {
            JsonUtil.error(resp, 403, "美容師不可提交諮詢"); return;
        }
        // Rule: 只有 Member 可以提交
        if (!"Member".equals(role)) {
            JsonUtil.error(resp, 403, "僅會員可提交諮詢"); return;
        }

        Map<String, Object> body = JsonUtil.readBody(req);
        String content = (String) body.get("content");

        // Rule: 諮詢內容不可為空
        if (content == null || content.isBlank()) {
            JsonUtil.badRequest(resp, "諮詢內容不可為空"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            long now = System.currentTimeMillis();
            PreparedStatement ps = conn.prepareStatement(
                "INSERT INTO consultations (member_user_id, content, status, created_at) VALUES (?, ?, '未回覆', ?)",
                Statement.RETURN_GENERATED_KEYS);
            ps.setInt(1, userId);
            ps.setString(2, content);
            ps.setLong(3, now);
            ps.executeUpdate();

            ResultSet keys = ps.getGeneratedKeys();
            keys.next();
            JsonUtil.created(resp, Map.of(
                "consultationId", keys.getInt(1),
                "status", "未回覆",
                "content", content
            ));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 回覆諮詢
     * Rule: 櫃檯人員可回覆未回覆的諮詢
     * Rule: 回覆內容不可為空
     * Rule: 非櫃檯人員不可回覆諮詢
     */
    private void replyConsultation(HttpServletRequest req, HttpServletResponse resp, int consultationId, String role, int userId) throws IOException {
        // Rule: 非櫃檯人員不可回覆諮詢
        if (!"Front Desk".equals(role) && !"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅櫃檯人員可回覆諮詢"); return;
        }

        Map<String, Object> body = JsonUtil.readBody(req);
        // Accept either "reply" (legacy) or "content" (current frontend payload)
        String reply = (String) body.get("reply");
        if (reply == null) reply = (String) body.get("content");

        // Rule: 回覆內容不可為空
        if (reply == null || reply.isBlank()) {
            JsonUtil.badRequest(resp, "回覆內容不可為空"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement checkPs = conn.prepareStatement(
                "SELECT status FROM consultations WHERE id = ?");
            checkPs.setInt(1, consultationId);
            ResultSet rs = checkPs.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            long now = System.currentTimeMillis();
            PreparedStatement update = conn.prepareStatement(
                "UPDATE consultations SET status = '已回覆', replied_by = ?, replied_content = ?, replied_at = ? WHERE id = ?");
            update.setInt(1, userId);
            update.setString(2, reply);
            update.setLong(3, now);
            update.setInt(4, consultationId);
            update.executeUpdate();

            JsonUtil.ok(resp, Map.of(
                "consultationId", consultationId,
                "status", "已回覆",
                "reply", reply
            ));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void listConsultations(HttpServletResponse resp, String role, int userId, String statusFilter) throws IOException {
        // 只接受 schema 定義的合法狀態值，其餘 (含 null / 空字串 / 不合法) 視為「不過濾」
        boolean filterByStatus = statusFilter != null
            && ("未回覆".equals(statusFilter) || "已回覆".equals(statusFilter));

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps;
            if ("Member".equals(role)) {
                if (filterByStatus) {
                    ps = conn.prepareStatement(
                        "SELECT c.*, u.name as member_name FROM consultations c JOIN users u ON c.member_user_id = u.id " +
                        "WHERE c.member_user_id = ? AND c.status = ? ORDER BY c.created_at DESC");
                    ps.setInt(1, userId);
                    ps.setString(2, statusFilter);
                } else {
                    ps = conn.prepareStatement(
                        "SELECT c.*, u.name as member_name FROM consultations c JOIN users u ON c.member_user_id = u.id " +
                        "WHERE c.member_user_id = ? ORDER BY c.created_at DESC");
                    ps.setInt(1, userId);
                }
            } else {
                if (filterByStatus) {
                    ps = conn.prepareStatement(
                        "SELECT c.*, u.name as member_name FROM consultations c JOIN users u ON c.member_user_id = u.id " +
                        "WHERE c.status = ? ORDER BY c.created_at DESC");
                    ps.setString(1, statusFilter);
                } else {
                    ps = conn.prepareStatement(
                        "SELECT c.*, u.name as member_name FROM consultations c JOIN users u ON c.member_user_id = u.id " +
                        "ORDER BY c.created_at DESC");
                }
            }
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("id", rs.getInt("id"));
                m.put("memberUserId", rs.getInt("member_user_id"));
                m.put("memberName", rs.getString("member_name"));
                m.put("content", rs.getString("content"));
                m.put("status", rs.getString("status"));
                m.put("repliedContent", rs.getString("replied_content"));
                m.put("repliedAt", rs.getObject("replied_at"));
                m.put("createdAt", rs.getLong("created_at"));
                list.add(m);
            }
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }
}
