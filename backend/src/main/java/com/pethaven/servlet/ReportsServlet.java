package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.sql.*;
import java.time.*;
import java.util.*;

/**
 * 系統管理員 — 分析報表
 *
 *   GET /api/reports/dashboard?period=month|quarter|year&ref=YYYY-MM-DD
 *
 *   period 預設 month；ref 為期間定錨日（預設今天），用來算「本月／本季／本年」
 *
 * 回傳:
 *   - summary:        當期營收、預約總數、完成數、取消率、平均客單價
 *   - revenueTrend:   過去 12 個月的營收序列（無視 period，給趨勢圖）
 *   - revenueByType:  當期按 booking_type 的營收明細
 *   - bookingTypeRatio:   當期 booking_type 比例（按預約筆數）
 *   - statusRatio:    當期 status 比例
 *   - topServices:    當期熱門服務（按非取消的 item 計次）
 *   - topGroomers:    當期熱門美容師（完成項目數 + 平均評分）
 *
 * 僅限 Administrator 存取。
 */
public class ReportsServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        if (!"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅系統管理員可檢視分析報表");
            return;
        }

        String path = req.getPathInfo();
        if (path == null || path.equals("/") || path.equals("/dashboard")) {
            dashboard(req, resp);
        } else {
            JsonUtil.notFound(resp);
        }
    }

    private void dashboard(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String period = Optional.ofNullable(req.getParameter("period")).orElse("month");
        String ref    = req.getParameter("ref"); // YYYY-MM-DD

        LocalDate refDate;
        try {
            refDate = (ref == null || ref.isBlank()) ? LocalDate.now() : LocalDate.parse(ref);
        } catch (Exception e) {
            JsonUtil.badRequest(resp, "ref 格式須為 YYYY-MM-DD"); return;
        }

        long[] range = periodRange(period, refDate);
        if (range == null) { JsonUtil.badRequest(resp, "period 須為 month / quarter / year"); return; }
        long startMs = range[0];
        long endMs   = range[1];

        try (Connection conn = DatabasePool.getConnection()) {
            Map<String, Object> result = new LinkedHashMap<>();
            result.put("period", period);
            result.put("range", Map.of("start", startMs, "end", endMs, "label", periodLabel(period, refDate)));
            result.put("summary",          summary(conn, startMs, endMs));
            result.put("revenueTrend",     revenueTrend(conn, refDate));
            result.put("revenueByType",    revenueByType(conn, startMs, endMs));
            result.put("bookingTypeRatio", bookingTypeRatio(conn, startMs, endMs));
            result.put("statusRatio",      statusRatio(conn, startMs, endMs));
            result.put("topServices",      topServices(conn, startMs, endMs));
            result.put("topGroomers",      topGroomers(conn, startMs, endMs));
            JsonUtil.ok(resp, result);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    // ─── 期間區間 ───────────────────────────────────────────────────────────

    /** 回傳 [startMs, endMs)，end 為「下一個期間的開始」(exclusive)。 */
    private long[] periodRange(String period, LocalDate ref) {
        ZoneId zone = ZoneId.systemDefault();
        LocalDate start, end;
        switch (period) {
            case "month":
                start = ref.withDayOfMonth(1);
                end   = start.plusMonths(1);
                break;
            case "quarter":
                int q = (ref.getMonthValue() - 1) / 3;
                start = LocalDate.of(ref.getYear(), q * 3 + 1, 1);
                end   = start.plusMonths(3);
                break;
            case "year":
                start = LocalDate.of(ref.getYear(), 1, 1);
                end   = start.plusYears(1);
                break;
            default:
                return null;
        }
        long s = start.atStartOfDay(zone).toInstant().toEpochMilli();
        long e = end  .atStartOfDay(zone).toInstant().toEpochMilli();
        return new long[]{s, e};
    }

    private String periodLabel(String period, LocalDate ref) {
        switch (period) {
            case "month":   return ref.getYear() + " 年 " + ref.getMonthValue() + " 月";
            case "quarter": {
                int q = (ref.getMonthValue() - 1) / 3;
                int startMonth = q * 3 + 1;
                int endMonth   = startMonth + 2;
                return ref.getYear() + " 年 " + startMonth + "-" + endMonth + " 月";
            }
            case "year":    return ref.getYear() + " 年";
            default:        return "";
        }
    }

    // ─── 摘要 ───────────────────────────────────────────────────────────────

    /**
     * 營收 = 期間內 payment 金額 − refund 金額（以 paid_at 為基準）。
     * 預約筆數 / 完成數 / 取消率以 created_at 為基準。
     */
    private Map<String, Object> summary(Connection conn, long startMs, long endMs) throws SQLException {
        long payment = 0, refund = 0;
        try (PreparedStatement ps = conn.prepareStatement(
                "SELECT COALESCE(SUM(CASE WHEN type='payment' THEN amount ELSE 0 END),0) AS pay, " +
                "       COALESCE(SUM(CASE WHEN type='refund'  THEN amount ELSE 0 END),0) AS ref " +
                "FROM payment_records WHERE paid_at >= ? AND paid_at < ?")) {
            ps.setLong(1, startMs); ps.setLong(2, endMs);
            try (ResultSet rs = ps.executeQuery()) {
                if (rs.next()) { payment = rs.getLong("pay"); refund = rs.getLong("ref"); }
            }
        }
        long netRevenue = payment - refund;

        int total = 0, completed = 0, cancelled = 0;
        try (PreparedStatement ps = conn.prepareStatement(
                "SELECT COUNT(*) AS total, " +
                "       SUM(CASE WHEN status='已完成' THEN 1 ELSE 0 END) AS completed, " +
                "       SUM(CASE WHEN status='已取消' THEN 1 ELSE 0 END) AS cancelled " +
                "FROM appointments WHERE created_at >= ? AND created_at < ?")) {
            ps.setLong(1, startMs); ps.setLong(2, endMs);
            try (ResultSet rs = ps.executeQuery()) {
                if (rs.next()) {
                    total = rs.getInt("total");
                    completed = rs.getInt("completed");
                    cancelled = rs.getInt("cancelled");
                }
            }
        }
        double cancelRate = total == 0 ? 0.0 : (cancelled * 100.0 / total);

        // 平均客單價：以期間內「實際發生過付款的不同預約」為基數，避免完成數
        // 與付款期間不對齊時除數變 0
        int paidAppts = 0;
        try (PreparedStatement ps = conn.prepareStatement(
                "SELECT COUNT(DISTINCT appointment_id) AS c FROM payment_records " +
                "WHERE type='payment' AND paid_at >= ? AND paid_at < ?")) {
            ps.setLong(1, startMs); ps.setLong(2, endMs);
            try (ResultSet rs = ps.executeQuery()) {
                if (rs.next()) paidAppts = rs.getInt("c");
            }
        }
        long avgOrder = paidAppts == 0 ? 0 : netRevenue / paidAppts;

        Map<String, Object> out = new LinkedHashMap<>();
        out.put("revenue",      netRevenue);
        out.put("paymentTotal", payment);
        out.put("refundTotal",  refund);
        out.put("appointments", total);
        out.put("completed",    completed);
        out.put("cancelled",    cancelled);
        out.put("cancelRate",   Math.round(cancelRate * 10) / 10.0); // 一位小數
        out.put("avgOrder",     avgOrder);
        return out;
    }

    // ─── 12 個月趨勢 ────────────────────────────────────────────────────────

    /** 過去 12 個月的淨營收（含 ref 當月）。 */
    private List<Map<String, Object>> revenueTrend(Connection conn, LocalDate ref) throws SQLException {
        ZoneId zone = ZoneId.systemDefault();
        LocalDate start = ref.withDayOfMonth(1).minusMonths(11);
        long startMs = start.atStartOfDay(zone).toInstant().toEpochMilli();
        long endMs   = ref.withDayOfMonth(1).plusMonths(1).atStartOfDay(zone).toInstant().toEpochMilli();

        // 預填 12 個月 0 元
        Map<String, long[]> bucket = new LinkedHashMap<>();
        for (int i = 0; i < 12; i++) {
            LocalDate m = start.plusMonths(i);
            String key = String.format("%04d-%02d", m.getYear(), m.getMonthValue());
            bucket.put(key, new long[]{0, 0}); // [payment, refund]
        }

        try (PreparedStatement ps = conn.prepareStatement(
                "SELECT paid_at, type, amount FROM payment_records WHERE paid_at >= ? AND paid_at < ?")) {
            ps.setLong(1, startMs); ps.setLong(2, endMs);
            try (ResultSet rs = ps.executeQuery()) {
                while (rs.next()) {
                    long ts = rs.getLong("paid_at");
                    String type = rs.getString("type");
                    long amt = rs.getLong("amount");
                    LocalDate d = Instant.ofEpochMilli(ts).atZone(zone).toLocalDate();
                    String key = String.format("%04d-%02d", d.getYear(), d.getMonthValue());
                    long[] cell = bucket.get(key);
                    if (cell == null) continue;
                    if ("payment".equals(type)) cell[0] += amt;
                    else                        cell[1] += amt;
                }
            }
        }

        List<Map<String, Object>> out = new ArrayList<>();
        for (Map.Entry<String, long[]> e : bucket.entrySet()) {
            Map<String, Object> m = new LinkedHashMap<>();
            m.put("month",   e.getKey());
            m.put("revenue", e.getValue()[0] - e.getValue()[1]);
            out.add(m);
        }
        return out;
    }

    // ─── 期間 booking_type 營收 ─────────────────────────────────────────────

    /**
     * 依 booking_type 拆分當期淨營收（payment − refund，paid_at 為基準）。
     */
    private List<Map<String, Object>> revenueByType(Connection conn, long startMs, long endMs) throws SQLException {
        List<Map<String, Object>> out = new ArrayList<>();
        try (PreparedStatement ps = conn.prepareStatement(
                "SELECT a.booking_type, " +
                "       COALESCE(SUM(CASE WHEN p.type='payment' THEN p.amount ELSE 0 END),0) AS pay, " +
                "       COALESCE(SUM(CASE WHEN p.type='refund'  THEN p.amount ELSE 0 END),0) AS ref " +
                "FROM payment_records p JOIN appointments a ON a.id = p.appointment_id " +
                "WHERE p.paid_at >= ? AND p.paid_at < ? " +
                "GROUP BY a.booking_type ORDER BY a.booking_type")) {
            ps.setLong(1, startMs); ps.setLong(2, endMs);
            try (ResultSet rs = ps.executeQuery()) {
                while (rs.next()) {
                    Map<String, Object> m = new LinkedHashMap<>();
                    m.put("bookingType", rs.getString("booking_type"));
                    m.put("revenue",     rs.getLong("pay") - rs.getLong("ref"));
                    out.add(m);
                }
            }
        }
        return out;
    }

    // ─── 比例：booking_type / status ───────────────────────────────────────

    private List<Map<String, Object>> bookingTypeRatio(Connection conn, long startMs, long endMs) throws SQLException {
        return countByColumn(conn,
            "SELECT booking_type AS k, COUNT(*) AS c FROM appointments " +
            "WHERE created_at >= ? AND created_at < ? GROUP BY booking_type ORDER BY c DESC",
            startMs, endMs);
    }

    private List<Map<String, Object>> statusRatio(Connection conn, long startMs, long endMs) throws SQLException {
        return countByColumn(conn,
            "SELECT status AS k, COUNT(*) AS c FROM appointments " +
            "WHERE created_at >= ? AND created_at < ? GROUP BY status ORDER BY c DESC",
            startMs, endMs);
    }

    private List<Map<String, Object>> countByColumn(Connection conn, String sql, long startMs, long endMs) throws SQLException {
        // 先算總數，再用總數算百分比
        List<Map<String, Object>> rows = new ArrayList<>();
        long total = 0;
        try (PreparedStatement ps = conn.prepareStatement(sql)) {
            ps.setLong(1, startMs); ps.setLong(2, endMs);
            try (ResultSet rs = ps.executeQuery()) {
                while (rs.next()) {
                    Map<String, Object> m = new LinkedHashMap<>();
                    m.put("label", rs.getString("k"));
                    long c = rs.getLong("c");
                    m.put("count", c);
                    total += c;
                    rows.add(m);
                }
            }
        }
        for (Map<String, Object> m : rows) {
            long c = ((Number) m.get("count")).longValue();
            double pct = total == 0 ? 0.0 : (c * 100.0 / total);
            m.put("percent", Math.round(pct * 10) / 10.0);
        }
        return rows;
    }

    // ─── 熱門服務 ───────────────────────────────────────────────────────────

    /**
     * 期間內被預約（且未取消）的服務排行。
     * 以 appointment_service_items 為單位、用 appointments.created_at 過濾期間。
     * 取前 10 名。
     */
    private List<Map<String, Object>> topServices(Connection conn, long startMs, long endMs) throws SQLException {
        List<Map<String, Object>> out = new ArrayList<>();
        try (PreparedStatement ps = conn.prepareStatement(
                "SELECT s.id, s.name, s.service_type, COUNT(*) AS cnt, COALESCE(SUM(s.price),0) AS revenue " +
                "FROM appointment_service_items i " +
                "JOIN appointments a ON a.id = i.appointment_id " +
                "JOIN services s ON s.id = i.service_id " +
                "WHERE a.created_at >= ? AND a.created_at < ? AND i.item_status <> '已取消' " +
                "GROUP BY s.id, s.name, s.service_type " +
                "ORDER BY cnt DESC, revenue DESC LIMIT 10")) {
            ps.setLong(1, startMs); ps.setLong(2, endMs);
            try (ResultSet rs = ps.executeQuery()) {
                while (rs.next()) {
                    Map<String, Object> m = new LinkedHashMap<>();
                    m.put("serviceId",   rs.getInt("id"));
                    m.put("name",        rs.getString("name"));
                    m.put("serviceType", rs.getString("service_type"));
                    m.put("count",       rs.getLong("cnt"));
                    m.put("revenue",     rs.getLong("revenue"));
                    out.add(m);
                }
            }
        }
        return out;
    }

    // ─── 熱門美容師 ─────────────────────────────────────────────────────────

    /**
     * 期間內被分派到（非取消）美容項目的美容師排行；附平均評分。
     * 平均評分以「該美容師負責項目所屬預約」的 reviews 為基準。
     */
    private List<Map<String, Object>> topGroomers(Connection conn, long startMs, long endMs) throws SQLException {
        List<Map<String, Object>> out = new ArrayList<>();
        try (PreparedStatement ps = conn.prepareStatement(
                "SELECT u.id, u.name, " +
                "       COUNT(*) AS cnt, " +
                "       SUM(CASE WHEN i.item_status='已完成' THEN 1 ELSE 0 END) AS completed, " +
                "       (SELECT ROUND(AVG(r.rating)::numeric, 2) FROM reviews r " +
                "          WHERE r.appointment_id IN (" +
                "            SELECT DISTINCT i2.appointment_id FROM appointment_service_items i2 " +
                "            WHERE i2.assigned_groomer_id = u.id" +
                "          )) AS avg_rating " +
                "FROM appointment_service_items i " +
                "JOIN appointments a ON a.id = i.appointment_id " +
                "JOIN users u ON u.id = i.assigned_groomer_id " +
                "WHERE a.created_at >= ? AND a.created_at < ? AND i.item_status <> '已取消' " +
                "  AND i.assigned_groomer_id IS NOT NULL " +
                "GROUP BY u.id, u.name " +
                "ORDER BY cnt DESC, completed DESC LIMIT 10")) {
            ps.setLong(1, startMs); ps.setLong(2, endMs);
            try (ResultSet rs = ps.executeQuery()) {
                while (rs.next()) {
                    Map<String, Object> m = new LinkedHashMap<>();
                    m.put("groomerId", rs.getInt("id"));
                    m.put("name",      rs.getString("name"));
                    m.put("count",     rs.getLong("cnt"));
                    m.put("completed", rs.getLong("completed"));
                    BigDecimalOrNull(rs, "avg_rating", m);
                    out.add(m);
                }
            }
        }
        return out;
    }

    private void BigDecimalOrNull(ResultSet rs, String col, Map<String, Object> m) throws SQLException {
        java.math.BigDecimal v = rs.getBigDecimal(col);
        m.put("avgRating", v == null ? null : v.doubleValue());
    }
}
