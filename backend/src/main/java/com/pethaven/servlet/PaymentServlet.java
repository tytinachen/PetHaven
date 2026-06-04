package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.sql.*;
import java.util.*;

/**
 * Feature: 付款記錄, 退款記錄
 * spec/features/付款記錄.feature
 * spec/features/退款記錄.feature
 *
 * PAYMENT RULES:
 * Rule: 付款僅限預約狀態為「服務完成_待交付」或「已完成」時才可建立
 * Rule: 付款金額須為正整數且不可為 0
 * Rule: 系統自動計算應付金額並記錄付款時間
 * Rule: 所有付款操作須留存 audit_log
 * Rule: 非櫃檯人員不可建立付款記錄
 *
 * REFUND RULES:
 * Rule: 退款僅限付款狀態為「已付款」時才可建立
 * Rule: 退款金額須為正整數且不可為 0
 * Rule: 累計退款金額不可超過原付款金額（允許多次部分退款）
 * Rule: refund_scope 必填，'full' = 整筆退款、'partial' = 部分項目退款
 * Rule: 所有退款操作須留存 audit_log
 * Rule: 非櫃檯人員不可建立退款記錄
 */
public class PaymentServlet extends HttpServlet {

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        String path = req.getPathInfo();

        // Rule: 非櫃檯人員不可建立付款/退款記錄
        if (!"Front Desk".equals(role) && !"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅櫃檯人員可處理付款記錄"); return;
        }

        if (path != null && path.equals("/refund")) {
            createRefund(req, resp, userId);
        } else {
            createPayment(req, resp, userId);
        }
    }

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String apptParam = req.getParameter("appointment_id");
        listPayments(resp, apptParam);
    }

    /**
     * Feature: 付款記錄
     */
    private void createPayment(HttpServletRequest req, HttpServletResponse resp, int operatorId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        Object apptIdObj = body.get("appointment_id");
        Object amountObj = body.get("amount");
        String method = (String) body.get("method");

        if (apptIdObj == null || amountObj == null) {
            JsonUtil.badRequest(resp, "appointment_id 與 amount 為必填"); return;
        }

        int apptId = Integer.parseInt(apptIdObj.toString());
        int amount;
        try {
            amount = Integer.parseInt(amountObj.toString());
        } catch (NumberFormatException e) {
            JsonUtil.badRequest(resp, "金額須為整數"); return;
        }

        // Rule: 付款金額須為正整數且不可為 0
        if (amount <= 0) {
            JsonUtil.badRequest(resp, "付款金額須為正整數且不可為 0"); return;
        }

        // Rule: 櫃檯收款方式僅限現金 / 信用卡 / 轉帳 / 行動支付（線上付款保留為未來擴充）
        if (method == null || method.isBlank()) method = "現金";
        if (!"現金".equals(method) && !"信用卡".equals(method)
            && !"轉帳".equals(method) && !"行動支付".equals(method)) {
            JsonUtil.badRequest(resp, "付款方式僅支援現金、信用卡、轉帳或行動支付"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement apptPs = conn.prepareStatement(
                "SELECT status, payment_status, estimated_fee FROM appointments WHERE id = ?");
            apptPs.setInt(1, apptId);
            ResultSet apptRs = apptPs.executeQuery();
            if (!apptRs.next()) { JsonUtil.notFound(resp); return; }

            String status = apptRs.getString("status");
            String paymentStatus = apptRs.getString("payment_status");

            // Rule: 付款僅限預約狀態為「服務完成_待交付」或「已完成」時才可建立
            if (!"服務完成_待交付".equals(status) && !"已完成".equals(status)) {
                JsonUtil.badRequest(resp, "付款僅限預約狀態為「服務完成_待交付」或「已完成」時才可建立"); return;
            }

            conn.setAutoCommit(false);
            try {
                long now = System.currentTimeMillis();

                // Insert payment record
                PreparedStatement ps = conn.prepareStatement(
                    "INSERT INTO payment_records (appointment_id, type, amount, method, paid_at, operator_user_id) VALUES (?, 'payment', ?, ?, ?, ?)",
                    Statement.RETURN_GENERATED_KEYS);
                ps.setInt(1, apptId);
                ps.setInt(2, amount);
                ps.setString(3, method);
                ps.setLong(4, now);
                ps.setInt(5, operatorId);
                ps.executeUpdate();

                ResultSet keys = ps.getGeneratedKeys();
                keys.next();
                int paymentId = keys.getInt(1);

                // Rule: 系統自動更新 payment_status = 已付款
                PreparedStatement updateAppt = conn.prepareStatement(
                    "UPDATE appointments SET payment_status = '已付款', updated_at = ? WHERE id = ?");
                updateAppt.setLong(1, now);
                updateAppt.setInt(2, apptId);
                updateAppt.executeUpdate();

                // Rule: 所有付款操作須留存 audit_log
                UserServlet.insertAuditLog(conn, operatorId, "付款", "payment_records", paymentId,
                    null, "{\"amount\":" + amount + ",\"type\":\"payment\"}");

                conn.commit();
                JsonUtil.created(resp, Map.of(
                    "paymentId", paymentId,
                    "appointmentId", apptId,
                    "amount", amount,
                    "paymentStatus", "已付款",
                    "paidAt", now
                ));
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

    /**
     * Feature: 退款記錄
     */
    private void createRefund(HttpServletRequest req, HttpServletResponse resp, int operatorId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        Object apptIdObj = body.get("appointment_id");
        Object amountObj = body.get("amount");
        String method = (String) body.get("method");
        String refundScope = (String) body.get("refund_scope");

        if (apptIdObj == null || amountObj == null) {
            JsonUtil.badRequest(resp, "appointment_id 與 amount 為必填"); return;
        }
        if (refundScope == null || !(refundScope.equals("full") || refundScope.equals("partial"))) {
            JsonUtil.badRequest(resp, "refund_scope 須為 full 或 partial"); return;
        }

        int apptId = Integer.parseInt(apptIdObj.toString());
        int amount;
        try {
            amount = Integer.parseInt(amountObj.toString());
        } catch (NumberFormatException e) {
            JsonUtil.badRequest(resp, "金額須為整數"); return;
        }

        // Rule: 退款金額須為正整數且不可為 0
        if (amount <= 0) {
            JsonUtil.badRequest(resp, "退款金額須為正整數且不可為 0"); return;
        }

        // Rule: 退款方式延用原付款方式（櫃檯支援現金 / 信用卡 / 匯款 / 行動支付；
        //   線上付款保留為未來擴充，原方式為線上的退款會自動沿用同方式）；
        //   傳入的 method 若非合法選項，從原付款紀錄查詢實際方式
        boolean methodIsKnown = "現金".equals(method) || "信用卡".equals(method)
            || "轉帳".equals(method) || "行動支付".equals(method);
        try (Connection conn = DatabasePool.getConnection()) {
            if (!methodIsKnown) {
                PreparedStatement lookupPs = conn.prepareStatement(
                    "SELECT method FROM payment_records WHERE appointment_id = ? AND type = 'payment' " +
                    "ORDER BY paid_at DESC LIMIT 1");
                lookupPs.setInt(1, apptId);
                ResultSet lookupRs = lookupPs.executeQuery();
                method = lookupRs.next() ? lookupRs.getString("method") : "現金";
            }

            PreparedStatement apptPs = conn.prepareStatement(
                "SELECT payment_status FROM appointments WHERE id = ?");
            apptPs.setInt(1, apptId);
            ResultSet apptRs = apptPs.executeQuery();
            if (!apptRs.next()) { JsonUtil.notFound(resp); return; }

            String paymentStatus = apptRs.getString("payment_status");

            // Rule: 退款僅限付款狀態為「已付款」時才可建立
            //   '已退款' 代表已全額退完、無可退；'待付款' 沒有可退金額
            if (!"已付款".equals(paymentStatus)) {
                JsonUtil.badRequest(resp, "退款僅限付款狀態為「已付款」時才可建立"); return;
            }

            // Rule: 累計退款金額不可超過原付款金額（允許多次部分退款）
            PreparedStatement totalsPs = conn.prepareStatement(
                "SELECT COALESCE(SUM(CASE WHEN type='payment' THEN amount ELSE 0 END), 0) AS paid, " +
                "       COALESCE(SUM(CASE WHEN type='refund'  THEN amount ELSE 0 END), 0) AS refunded " +
                "FROM payment_records WHERE appointment_id = ?");
            totalsPs.setInt(1, apptId);
            ResultSet totalsRs = totalsPs.executeQuery();
            int totalPaid = 0, totalRefunded = 0;
            if (totalsRs.next()) {
                totalPaid = totalsRs.getInt("paid");
                totalRefunded = totalsRs.getInt("refunded");
            }
            int refundable = totalPaid - totalRefunded;
            if (amount > refundable) {
                JsonUtil.badRequest(resp,
                    "退款金額（" + amount + "）不可超過剩餘可退金額（" + refundable + "）"); return;
            }

            conn.setAutoCommit(false);
            try {
                long now = System.currentTimeMillis();

                PreparedStatement ps = conn.prepareStatement(
                    "INSERT INTO payment_records (appointment_id, type, amount, method, paid_at, operator_user_id, refund_scope) " +
                    "VALUES (?, 'refund', ?, ?, ?, ?, ?)",
                    Statement.RETURN_GENERATED_KEYS);
                ps.setInt(1, apptId);
                ps.setInt(2, amount);
                ps.setString(3, method);
                ps.setLong(4, now);
                ps.setInt(5, operatorId);
                ps.setString(6, refundScope);
                ps.executeUpdate();

                ResultSet keys = ps.getGeneratedKeys();
                keys.next();
                int refundId = keys.getInt(1);

                // 若累計退款 = 已付款，狀態進為「已退款」；否則維持「已付款」
                String newPaymentStatus = (totalRefunded + amount >= totalPaid) ? "已退款" : "已付款";
                PreparedStatement updateAppt = conn.prepareStatement(
                    "UPDATE appointments SET payment_status = ?, updated_at = ? WHERE id = ?");
                updateAppt.setString(1, newPaymentStatus);
                updateAppt.setLong(2, now);
                updateAppt.setInt(3, apptId);
                updateAppt.executeUpdate();

                // Rule: 所有退款操作須留存 audit_log
                UserServlet.insertAuditLog(conn, operatorId, "退款", "payment_records", refundId,
                    null, "{\"amount\":" + amount + ",\"type\":\"refund\",\"scope\":\"" + refundScope + "\"}");

                conn.commit();
                JsonUtil.created(resp, Map.of(
                    "refundId", refundId,
                    "appointmentId", apptId,
                    "amount", amount,
                    "refundScope", refundScope,
                    "paymentStatus", newPaymentStatus
                ));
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

    private void listPayments(HttpServletResponse resp, String apptParam) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps;
            if (apptParam != null) {
                ps = conn.prepareStatement(
                    "SELECT pr.*, u.name as operator_name FROM payment_records pr " +
                    "JOIN users u ON pr.operator_user_id = u.id WHERE pr.appointment_id = ? ORDER BY pr.paid_at DESC");
                ps.setInt(1, Integer.parseInt(apptParam));
            } else {
                ps = conn.prepareStatement(
                    "SELECT pr.*, u.name as operator_name FROM payment_records pr " +
                    "JOIN users u ON pr.operator_user_id = u.id ORDER BY pr.paid_at DESC LIMIT 100");
            }
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("id", rs.getInt("id"));
                m.put("appointmentId", rs.getInt("appointment_id"));
                m.put("type", rs.getString("type"));
                m.put("amount", rs.getInt("amount"));
                m.put("method", rs.getString("method"));
                m.put("paidAt", rs.getLong("paid_at"));
                m.put("operatorName", rs.getString("operator_name"));
                m.put("refundScope", rs.getString("refund_scope"));
                list.add(m);
            }
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }
}
