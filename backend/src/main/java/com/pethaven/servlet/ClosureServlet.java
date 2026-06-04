package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.sql.*;
import java.util.*;

/**
 * Feature: FR-AD-07 服務資源規則臨時異動
 *
 * 統一處理三類臨時異動：
 *   - 場館公休（target_kind='all'）
 *   - 房間維修（target_kind='lodging_room' → lodging_rooms.id）
 *   - 美容師請假（target_kind='groomer' → users.id）
 *
 * Rule: 僅管理員可建立 / 修改 / 解除異動，櫃檯與美容師可讀取
 * Rule: 建立時若與既有「待服務 / 進行中」預約時段有交集，回 409 並列出衝突清單
 * Rule: 解除採軟刪除（cancelled_at），保留稽核脈絡
 * Rule: 所有寫入動作均寫入 audit_logs
 */
public class ClosureServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        // Rule: 會員不可查看資源異動清單（內部運營資訊）
        if ("Member".equals(role)) { JsonUtil.error(resp, 403, "無權限"); return; }

        String path = req.getPathInfo();
        if (path != null && path.matches("/\\d+")) {
            getClosure(resp, Integer.parseInt(path.substring(1)));
        } else {
            listClosures(req, resp);
        }
    }

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        if (!"Administrator".equals(role)) { JsonUtil.error(resp, 403, "僅管理員可建立資源異動"); return; }

        createClosure(req, resp, userId);
    }

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        if (!"Administrator".equals(role)) { JsonUtil.error(resp, 403, "僅管理員可修改資源異動"); return; }

        String path = req.getPathInfo();
        if (path != null && path.matches("/\\d+")) {
            updateClosure(req, resp, Integer.parseInt(path.substring(1)), userId);
        } else if (path != null && path.matches("/\\d+/cancel")) {
            cancelClosure(resp, Integer.parseInt(path.split("/")[1]), userId);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    // ────────────────────────────────────────────────────────────────────────
    // Query
    // ────────────────────────────────────────────────────────────────────────

    private void listClosures(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String fromParam = req.getParameter("from");
        String toParam = req.getParameter("to");
        String includeCancelled = req.getParameter("include_cancelled");

        StringBuilder sql = new StringBuilder(
            "SELECT c.*, u.name AS created_by_name " +
            "FROM resource_closures c JOIN users u ON u.id = c.created_by WHERE 1=1");
        List<Object> params = new ArrayList<>();
        if (!"true".equalsIgnoreCase(includeCancelled)) {
            sql.append(" AND c.cancelled_at IS NULL");
        }
        if (fromParam != null && !fromParam.isBlank()) {
            sql.append(" AND c.end_at >= ?"); params.add(Long.parseLong(fromParam));
        }
        if (toParam != null && !toParam.isBlank()) {
            sql.append(" AND c.start_at <= ?"); params.add(Long.parseLong(toParam));
        }
        sql.append(" ORDER BY c.start_at DESC");

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(sql.toString());
            for (int i = 0; i < params.size(); i++) ps.setObject(i + 1, params.get(i));
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) list.add(rowToMap(rs, true));
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void getClosure(HttpServletResponse resp, int id) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT c.*, u.name AS created_by_name FROM resource_closures c " +
                "JOIN users u ON u.id = c.created_by WHERE c.id = ?");
            ps.setInt(1, id);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }
            JsonUtil.ok(resp, rowToMap(rs, true));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    // ────────────────────────────────────────────────────────────────────────
    // Create
    // ────────────────────────────────────────────────────────────────────────

    private void createClosure(HttpServletRequest req, HttpServletResponse resp, int userId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        String closureType = asString(body.get("closure_type"));
        String targetKind = asString(body.get("target_kind"));
        Long startAt = asLong(body.get("start_at"));
        Long endAt = asLong(body.get("end_at"));
        Integer targetId = asInt(body.get("target_id"));
        String reason = asString(body.get("reason"));
        boolean dryRun = Boolean.TRUE.equals(body.get("dry_run"));

        String validation = validatePayload(closureType, targetKind, targetId, startAt, endAt);
        if (validation != null) { JsonUtil.badRequest(resp, validation); return; }

        try (Connection conn = DatabasePool.getConnection()) {
            conn.setAutoCommit(false);
            try {
                // Step 1: 找出所有衝突的預約
                List<int[]> conflictItems = findConflictingItems(conn, targetKind, targetId, startAt, endAt);

                // Step 2: 對每筆衝突嘗試自動改派（dry-run 模式不寫入）
                ReassignmentResult result = attemptReassignment(conn, conflictItems, targetKind, targetId, startAt, endAt, dryRun);

                if (dryRun) {
                    conn.rollback();
                    JsonUtil.ok(resp, Map.of(
                        "dryRun", true,
                        "conflictCount", result.affectedAppointments.size(),
                        "autoReassigned", result.autoReassignedCount,
                        "needManual", result.affectedAppointments.size() - result.autoReassignedCount,
                        "affectedAppointments", result.affectedAppointments
                    ));
                    return;
                }

                // Step 3: 建立 closure 本體
                PreparedStatement ps = conn.prepareStatement(
                    "INSERT INTO resource_closures " +
                    "(closure_type, target_kind, target_id, start_at, end_at, reason, created_by, created_at) " +
                    "VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                    Statement.RETURN_GENERATED_KEYS);
                ps.setString(1, closureType);
                ps.setString(2, targetKind);
                if (targetId == null) ps.setNull(3, Types.INTEGER);
                else ps.setInt(3, targetId);
                ps.setLong(4, startAt);
                ps.setLong(5, endAt);
                ps.setString(6, reason);
                ps.setInt(7, userId);
                ps.setLong(8, System.currentTimeMillis());
                ps.executeUpdate();
                ResultSet keys = ps.getGeneratedKeys();
                int newId = keys.next() ? keys.getInt(1) : -1;

                // Step 4: 真正套用改派結果 + 把衝突預約推到「待客戶確認」
                applyReassignment(conn, result, newId, closureType, reason, userId);

                Map<String, Object> auditAfter = new HashMap<>();
                auditAfter.put("closure_type", closureType);
                auditAfter.put("target_kind", targetKind);
                auditAfter.put("target_id", targetId);
                auditAfter.put("start_at", startAt);
                auditAfter.put("end_at", endAt);
                auditAfter.put("affected_appointments", result.affectedAppointments.size());
                auditAfter.put("auto_reassigned", result.autoReassignedCount);
                UserServlet.insertAuditLog(conn, userId, "建立資源異動", "resource_closure", newId,
                    null, JsonUtil.mapper.writeValueAsString(auditAfter));

                conn.commit();
                JsonUtil.created(resp, Map.of(
                    "closureId", newId,
                    "conflictCount", result.affectedAppointments.size(),
                    "autoReassigned", result.autoReassignedCount,
                    "needManual", result.affectedAppointments.size() - result.autoReassignedCount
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

    // ────────────────────────────────────────────────────────────────────────
    // 自動改派核心邏輯
    // ────────────────────────────────────────────────────────────────────────

    private static class ItemChange {
        int appointmentId;
        Integer itemId;       // null 代表整個 appointment 級別（旅宿房間 lock 改派）
        String kind;          // "lodging_room" | "groomer" | "venue"
        Integer oldResourceId;
        Integer newResourceId;
        boolean reassigned;
    }

    private static class ReassignmentResult {
        // 受影響的 appointment_id → 該 appt 的 ItemChange 清單
        Map<Integer, List<ItemChange>> changesByAppt = new HashMap<>();
        // 摘要清單，回傳給前端顯示
        List<Map<String, Object>> affectedAppointments = new ArrayList<>();
        int autoReassignedCount = 0;
    }

    /**
     * 找出所有受影響的 (appointmentId, itemId-or-null) 配對。
     * - 房間維修 / 場館公休 → 從 resource_locks 找到 lodging room item
     * - 美容師請假 / 場館公休 → 從 appointment_service_items 找 groomer item
     */
    private List<int[]> findConflictingItems(Connection conn, String targetKind, Integer targetId,
                                              long startAt, long endAt) throws SQLException {
        List<int[]> items = new ArrayList<>(); // [appointmentId, itemId-or-0, kind: 0=lodging,1=groomer]

        boolean checkLodging = "all".equals(targetKind) || "lodging_room".equals(targetKind);
        boolean checkGroomer = "all".equals(targetKind) || "groomer".equals(targetKind);

        if (checkLodging) {
            String sql = "SELECT DISTINCT rl.appointment_id, rl.resource_id " +
                "FROM resource_locks rl " +
                "JOIN appointments a ON a.id = rl.appointment_id " +
                "WHERE rl.deleted_at IS NULL AND rl.lock_type = 'room' " +
                "  AND rl.start_at < ? AND rl.end_at > ? " +
                "  AND a.status = '待服務'";
            if ("lodging_room".equals(targetKind)) sql += " AND rl.resource_id = ?";
            PreparedStatement ps = conn.prepareStatement(sql);
            ps.setLong(1, endAt); ps.setLong(2, startAt);
            if ("lodging_room".equals(targetKind)) ps.setInt(3, targetId);
            ResultSet rs = ps.executeQuery();
            while (rs.next()) items.add(new int[]{ rs.getInt(1), rs.getInt(2), 0 });
        }

        if (checkGroomer) {
            String sql = "SELECT i.appointment_id, i.id, i.assigned_groomer_id " +
                "FROM appointment_service_items i " +
                "JOIN appointments a ON a.id = i.appointment_id " +
                "WHERE i.start_at IS NOT NULL AND i.start_at < ? AND i.end_at > ? " +
                "  AND i.item_status = '待服務' AND a.status = '待服務'";
            if ("groomer".equals(targetKind)) sql += " AND i.assigned_groomer_id = ?";
            PreparedStatement ps = conn.prepareStatement(sql);
            ps.setLong(1, endAt); ps.setLong(2, startAt);
            if ("groomer".equals(targetKind)) ps.setInt(3, targetId);
            ResultSet rs = ps.executeQuery();
            while (rs.next()) items.add(new int[]{ rs.getInt(1), rs.getInt(2), 1 });
        }

        return items;
    }

    /**
     * 對每筆衝突 item 嘗試找替代資源。dryRun=true 時不寫 DB。
     */
    private ReassignmentResult attemptReassignment(Connection conn, List<int[]> conflicts,
                                                    String targetKind, Integer targetId,
                                                    long closureStart, long closureEnd, boolean dryRun) throws SQLException {
        ReassignmentResult result = new ReassignmentResult();
        Set<Integer> seenAppointments = new HashSet<>();

        for (int[] row : conflicts) {
            int apptId = row[0];
            int oldResId = row[1];
            int kind = row[2];

            ItemChange ch = new ItemChange();
            ch.appointmentId = apptId;
            ch.oldResourceId = oldResId;

            if (kind == 0) {
                // 旅宿房間
                ch.kind = "lodging_room";
                ch.itemId = null;
                if ("all".equals(targetKind)) {
                    // 場館公休：無法替代
                    ch.reassigned = false;
                } else {
                    Integer newRoom = findAlternativeRoom(conn, apptId, oldResId, closureStart, closureEnd);
                    if (newRoom != null) {
                        ch.newResourceId = newRoom;
                        ch.reassigned = true;
                    }
                }
            } else {
                // 美容師
                int itemId = oldResId; // 注意：對 groomer 我們存的是 item_id；assigned_groomer_id 之後查
                ch.itemId = itemId;
                ch.kind = "groomer";
                // 取得原本 groomer_id + service_id
                PreparedStatement gpps = conn.prepareStatement(
                    "SELECT assigned_groomer_id, service_id, start_at, end_at FROM appointment_service_items WHERE id = ?");
                gpps.setInt(1, itemId);
                ResultSet grs = gpps.executeQuery();
                if (!grs.next()) continue;
                ch.oldResourceId = grs.getInt("assigned_groomer_id");
                int svcId = grs.getInt("service_id");
                long iStart = grs.getLong("start_at");
                long iEnd = grs.getLong("end_at");

                if ("all".equals(targetKind)) {
                    ch.reassigned = false;
                } else {
                    Integer newGroomer = findAlternativeGroomer(conn, svcId, ch.oldResourceId, iStart, iEnd);
                    if (newGroomer != null) {
                        ch.newResourceId = newGroomer;
                        ch.reassigned = true;
                    }
                }
            }

            result.changesByAppt.computeIfAbsent(apptId, k -> new ArrayList<>()).add(ch);
            if (ch.reassigned) result.autoReassignedCount++;
            seenAppointments.add(apptId);
        }

        // 組摘要
        for (int apptId : seenAppointments) {
            List<ItemChange> changes = result.changesByAppt.get(apptId);
            boolean anyReassigned = changes.stream().anyMatch(c -> c.reassigned);
            boolean allReassigned = changes.stream().allMatch(c -> c.reassigned);
            Map<String, Object> summary = new HashMap<>();
            summary.put("appointmentId", apptId);
            // 抓 appointment_no、member name、phone
            PreparedStatement infoPs = conn.prepareStatement(
                "SELECT a.appointment_no, u.name, u.phone FROM appointments a " +
                "JOIN users u ON u.id = a.member_user_id WHERE a.id = ?");
            infoPs.setInt(1, apptId);
            ResultSet irs = infoPs.executeQuery();
            if (irs.next()) {
                summary.put("appointmentNo", irs.getString(1));
                summary.put("memberName", irs.getString(2));
                summary.put("memberPhone", irs.getString(3));
            }
            summary.put("autoReassigned", allReassigned);
            summary.put("partialReassigned", anyReassigned && !allReassigned);
            result.affectedAppointments.add(summary);
        }

        return result;
    }

    private Integer findAlternativeRoom(Connection conn, int apptId, int excludeRoomId, long start, long end) throws SQLException {
        PreparedStatement ps = conn.prepareStatement(
            "SELECT lr.id FROM lodging_rooms lr " +
            "JOIN appointments a ON a.id = ? " +
            "JOIN pets p ON p.id = a.pet_id " +
            "WHERE lr.pet_type_scope = p.pet_type AND lr.is_active = true AND lr.id <> ? " +
            "  AND lr.id NOT IN (SELECT resource_id FROM resource_locks WHERE lock_type = 'room' " +
            "    AND deleted_at IS NULL AND start_at < ? AND end_at > ?) " +
            "  AND NOT EXISTS (SELECT 1 FROM resource_closures c WHERE c.cancelled_at IS NULL " +
            "    AND c.start_at < ? AND c.end_at > ? " +
            "    AND (c.target_kind = 'all' OR (c.target_kind = 'lodging_room' AND c.target_id = lr.id))) " +
            "LIMIT 1");
        ps.setInt(1, apptId); ps.setInt(2, excludeRoomId);
        ps.setLong(3, end); ps.setLong(4, start);
        ps.setLong(5, end); ps.setLong(6, start);
        ResultSet rs = ps.executeQuery();
        return rs.next() ? rs.getInt(1) : null;
    }

    private Integer findAlternativeGroomer(Connection conn, int svcId, int excludeGroomerId, long start, long end) throws SQLException {
        long lockEnd = end + 30L * 60L * 1000L;
        PreparedStatement ps = conn.prepareStatement(
            "SELECT DISTINCT u.id FROM users u " +
            "JOIN groomer_services gs ON u.id = gs.groomer_user_id AND gs.service_id = ? " +
            "WHERE u.role = 'Groomer' AND u.account_status = '啟用' AND u.id <> ? " +
            "  AND u.id NOT IN (SELECT resource_id FROM resource_locks WHERE lock_type = 'groomer' " +
            "    AND deleted_at IS NULL AND start_at < ? AND end_at > ?) " +
            "  AND NOT EXISTS (SELECT 1 FROM resource_closures c WHERE c.cancelled_at IS NULL " +
            "    AND c.start_at < ? AND c.end_at > ? " +
            "    AND (c.target_kind = 'all' OR (c.target_kind = 'groomer' AND c.target_id = u.id))) " +
            "LIMIT 1");
        ps.setInt(1, svcId); ps.setInt(2, excludeGroomerId);
        ps.setLong(3, lockEnd); ps.setLong(4, start);
        ps.setLong(5, lockEnd); ps.setLong(6, start);
        ResultSet rs = ps.executeQuery();
        return rs.next() ? rs.getInt(1) : null;
    }

    /**
     * 真正套用改派：
     *  - 已改派的：更新 resource_locks / appointment_service_items 指向新資源
     *  - 全部 appointment：status → 待客戶確認，寫 snapshot + reason
     *  - 寫 audit_log
     */
    private void applyReassignment(Connection conn, ReassignmentResult result, int closureId,
                                    String closureType, String reason, int userId) throws SQLException, IOException {
        long now = System.currentTimeMillis();
        for (Map.Entry<Integer, List<ItemChange>> e : result.changesByAppt.entrySet()) {
            int apptId = e.getKey();
            List<ItemChange> changes = e.getValue();

            // 套用每筆 change
            List<Map<String, Object>> snapshotChanges = new ArrayList<>();
            for (ItemChange ch : changes) {
                Map<String, Object> snap = new HashMap<>();
                snap.put("kind", ch.kind);
                snap.put("itemId", ch.itemId);
                snap.put("oldResourceId", ch.oldResourceId);
                snap.put("newResourceId", ch.newResourceId);
                snap.put("reassigned", ch.reassigned);
                snapshotChanges.add(snap);

                if (!ch.reassigned) continue;

                if ("lodging_room".equals(ch.kind)) {
                    PreparedStatement upd = conn.prepareStatement(
                        "UPDATE resource_locks SET resource_id = ? " +
                        "WHERE appointment_id = ? AND lock_type = 'room' AND resource_id = ? AND deleted_at IS NULL");
                    upd.setInt(1, ch.newResourceId);
                    upd.setInt(2, apptId);
                    upd.setInt(3, ch.oldResourceId);
                    upd.executeUpdate();
                } else if ("groomer".equals(ch.kind)) {
                    // 更新 item assigned_groomer_id
                    PreparedStatement upd = conn.prepareStatement(
                        "UPDATE appointment_service_items SET assigned_groomer_id = ? WHERE id = ?");
                    upd.setInt(1, ch.newResourceId);
                    upd.setInt(2, ch.itemId);
                    upd.executeUpdate();
                    // 更新 lock
                    PreparedStatement updLock = conn.prepareStatement(
                        "UPDATE resource_locks SET resource_id = ? " +
                        "WHERE appointment_id = ? AND lock_type = 'groomer' AND resource_id = ? AND deleted_at IS NULL");
                    updLock.setInt(1, ch.newResourceId);
                    updLock.setInt(2, apptId);
                    updLock.setInt(3, ch.oldResourceId);
                    updLock.executeUpdate();
                }
            }

            // 更新 appointment status
            Map<String, Object> snapshot = new HashMap<>();
            snapshot.put("closureId", closureId);
            snapshot.put("closureType", closureType);
            snapshot.put("reason", reason);
            snapshot.put("autoReassignedAll", changes.stream().allMatch(c -> c.reassigned));
            snapshot.put("changes", snapshotChanges);
            String snapshotJson = JsonUtil.mapper.writeValueAsString(snapshot);

            PreparedStatement upd = conn.prepareStatement(
                "UPDATE appointments SET status = '待客戶確認', " +
                "confirm_required_reason = ?, reassignment_snapshot = ?, " +
                "triggered_by_closure_id = ?, pending_since = ?, updated_at = ? WHERE id = ?");
            upd.setString(1, buildHumanReason(closureType, reason, changes));
            upd.setString(2, snapshotJson);
            upd.setInt(3, closureId);
            upd.setLong(4, now);
            upd.setLong(5, now);
            upd.setInt(6, apptId);
            upd.executeUpdate();

            // 寫 audit
            UserServlet.insertAuditLog(conn, userId, "自動改派", "appointments", apptId, null, snapshotJson);
        }
    }

    private String buildHumanReason(String closureType, String reason, List<ItemChange> changes) {
        boolean allReassigned = changes.stream().allMatch(c -> c.reassigned);
        String base;
        if (allReassigned) {
            base = String.format("因「%s」（%s），系統已為您自動改派替代資源，請確認是否接受。",
                closureType, reason == null || reason.isBlank() ? "店家臨時異動" : reason);
        } else {
            base = String.format("因「%s」（%s），系統無法為您自動安排替代資源，請選擇改期或取消。",
                closureType, reason == null || reason.isBlank() ? "店家臨時異動" : reason);
        }
        return base;
    }

    // ────────────────────────────────────────────────────────────────────────
    // Update / Cancel
    // ────────────────────────────────────────────────────────────────────────

    private void updateClosure(HttpServletRequest req, HttpServletResponse resp, int id, int userId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);

        try (Connection conn = DatabasePool.getConnection()) {
            conn.setAutoCommit(false);
            try {
                PreparedStatement getPs = conn.prepareStatement("SELECT * FROM resource_closures WHERE id = ?");
                getPs.setInt(1, id);
                ResultSet rs = getPs.executeQuery();
                if (!rs.next()) { conn.rollback(); JsonUtil.notFound(resp); return; }
                if (rs.getObject("cancelled_at") != null) {
                    conn.rollback(); JsonUtil.badRequest(resp, "已解除的異動不可修改"); return;
                }
                Map<String, Object> before = rowToMap(rs, false);

                long newStart = body.containsKey("start_at") ? asLong(body.get("start_at")) : rs.getLong("start_at");
                long newEnd = body.containsKey("end_at") ? asLong(body.get("end_at")) : rs.getLong("end_at");
                String newReason = body.containsKey("reason") ? asString(body.get("reason")) : rs.getString("reason");
                if (newEnd <= newStart) {
                    conn.rollback(); JsonUtil.badRequest(resp, "結束時間須晚於開始時間"); return;
                }

                PreparedStatement upd = conn.prepareStatement(
                    "UPDATE resource_closures SET start_at = ?, end_at = ?, reason = ? WHERE id = ?");
                upd.setLong(1, newStart);
                upd.setLong(2, newEnd);
                upd.setString(3, newReason);
                upd.setInt(4, id);
                upd.executeUpdate();

                UserServlet.insertAuditLog(conn, userId, "修改資源異動", "resource_closure", id,
                    JsonUtil.mapper.writeValueAsString(before),
                    JsonUtil.mapper.writeValueAsString(Map.of(
                        "start_at", newStart, "end_at", newEnd, "reason", newReason)));

                conn.commit();
                JsonUtil.ok(resp, Map.of("closureId", id, "message", "更新成功"));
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

    private void cancelClosure(HttpServletResponse resp, int id, int userId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            conn.setAutoCommit(false);
            try {
                PreparedStatement getPs = conn.prepareStatement("SELECT * FROM resource_closures WHERE id = ?");
                getPs.setInt(1, id);
                ResultSet rs = getPs.executeQuery();
                if (!rs.next()) { conn.rollback(); JsonUtil.notFound(resp); return; }
                if (rs.getObject("cancelled_at") != null) {
                    conn.rollback(); JsonUtil.badRequest(resp, "此異動已解除"); return;
                }

                long now = System.currentTimeMillis();
                PreparedStatement upd = conn.prepareStatement(
                    "UPDATE resource_closures SET cancelled_at = ?, cancelled_by = ? WHERE id = ?");
                upd.setLong(1, now);
                upd.setInt(2, userId);
                upd.setInt(3, id);
                upd.executeUpdate();

                UserServlet.insertAuditLog(conn, userId, "解除資源異動", "resource_closure", id, null, null);

                conn.commit();
                JsonUtil.ok(resp, Map.of("closureId", id, "cancelledAt", now));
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

    // ────────────────────────────────────────────────────────────────────────
    // Helpers
    // ────────────────────────────────────────────────────────────────────────

    private String validatePayload(String closureType, String targetKind, Integer targetId, Long startAt, Long endAt) {
        if (closureType == null || targetKind == null || startAt == null || endAt == null) {
            return "closure_type / target_kind / start_at / end_at 為必填";
        }
        if (endAt <= startAt) return "結束時間須晚於開始時間";
        boolean isAll = "all".equals(targetKind);
        if (isAll && targetId != null) return "場館公休不需指定 target_id";
        if (!isAll && targetId == null) return "請指定 target_id";
        if (isAll && !"場館公休".equals(closureType)) return "target_kind=all 僅可用於『場館公休』";
        if ("lodging_room".equals(targetKind) && !"房間維修".equals(closureType))
            return "target_kind=lodging_room 須對應『房間維修』";
        if ("groomer".equals(targetKind) && !"美容師請假".equals(closureType))
            return "target_kind=groomer 須對應『美容師請假』";
        return null;
    }

    /**
     * 查找在指定資源 + 時段內、狀態為待服務或進行中的預約 / 服務項目。
     */
    private List<Map<String, Object>> findConflictingAppointments(Connection conn, String targetKind, Integer targetId,
                                                                   long startAt, long endAt) throws SQLException {
        List<Map<String, Object>> conflicts = new ArrayList<>();

        // 場館公休：任何時段落入區間的待服務 / 進行中預約都算衝突
        if ("all".equals(targetKind)) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT DISTINCT a.id, a.appointment_no, a.status, a.check_in_at, a.check_out_at, a.service_at " +
                "FROM appointments a " +
                "LEFT JOIN appointment_service_items i ON i.appointment_id = a.id " +
                "WHERE a.status IN ('待服務', '服務完成_待交付') " +
                "  AND ((a.check_in_at IS NOT NULL AND a.check_in_at < ? AND a.check_out_at > ?) " +
                "    OR (i.start_at IS NOT NULL AND i.start_at < ? AND i.end_at > ?))");
            ps.setLong(1, endAt); ps.setLong(2, startAt);
            ps.setLong(3, endAt); ps.setLong(4, startAt);
            ResultSet rs = ps.executeQuery();
            while (rs.next()) conflicts.add(conflictRow(rs));
            return conflicts;
        }

        // 房間維修：resource_locks 持有該 room 且時段交集
        if ("lodging_room".equals(targetKind)) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT DISTINCT a.id, a.appointment_no, a.status, a.check_in_at, a.check_out_at " +
                "FROM resource_locks rl " +
                "JOIN appointments a ON a.id = rl.appointment_id " +
                "WHERE rl.deleted_at IS NULL AND rl.lock_type = 'lodging_room' " +
                "  AND rl.resource_id = ? AND rl.start_at < ? AND rl.end_at > ? " +
                "  AND a.status IN ('待服務', '服務完成_待交付')");
            ps.setInt(1, targetId); ps.setLong(2, endAt); ps.setLong(3, startAt);
            ResultSet rs = ps.executeQuery();
            while (rs.next()) conflicts.add(conflictRow(rs));
            return conflicts;
        }

        // 美容師請假：指派給該美容師的 service item 時段交集
        if ("groomer".equals(targetKind)) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT DISTINCT a.id, a.appointment_no, a.status, i.start_at, i.end_at " +
                "FROM appointment_service_items i " +
                "JOIN appointments a ON a.id = i.appointment_id " +
                "WHERE i.assigned_groomer_id = ? " +
                "  AND i.start_at IS NOT NULL AND i.start_at < ? AND i.end_at > ? " +
                "  AND i.item_status IN ('待服務', '進行中') " +
                "  AND a.status IN ('待服務', '服務完成_待交付')");
            ps.setInt(1, targetId); ps.setLong(2, endAt); ps.setLong(3, startAt);
            ResultSet rs = ps.executeQuery();
            while (rs.next()) conflicts.add(conflictRow(rs));
            return conflicts;
        }

        return conflicts;
    }

    private Map<String, Object> conflictRow(ResultSet rs) throws SQLException {
        Map<String, Object> m = new HashMap<>();
        m.put("appointmentId", rs.getInt("id"));
        m.put("appointmentNo", rs.getString("appointment_no"));
        m.put("status", rs.getString("status"));
        return m;
    }

    private Map<String, Object> rowToMap(ResultSet rs, boolean includeJoin) throws SQLException {
        Map<String, Object> m = new HashMap<>();
        m.put("id", rs.getInt("id"));
        m.put("closureType", rs.getString("closure_type"));
        m.put("targetKind", rs.getString("target_kind"));
        Object tid = rs.getObject("target_id");
        m.put("targetId", tid);
        m.put("startAt", rs.getLong("start_at"));
        m.put("endAt", rs.getLong("end_at"));
        m.put("reason", rs.getString("reason"));
        m.put("createdBy", rs.getInt("created_by"));
        m.put("createdAt", rs.getLong("created_at"));
        Object cAt = rs.getObject("cancelled_at");
        m.put("cancelledAt", cAt);
        m.put("cancelledBy", rs.getObject("cancelled_by"));
        if (includeJoin) m.put("createdByName", rs.getString("created_by_name"));
        return m;
    }

    private static String asString(Object o) { return o == null ? null : o.toString(); }
    private static Long asLong(Object o) {
        if (o == null) return null;
        if (o instanceof Number n) return n.longValue();
        return Long.parseLong(o.toString());
    }
    private static Integer asInt(Object o) {
        if (o == null) return null;
        if (o instanceof Number n) return n.intValue();
        return Integer.parseInt(o.toString());
    }
}
