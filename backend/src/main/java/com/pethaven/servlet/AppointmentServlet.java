package com.pethaven.servlet;

import java.io.IOException;
import java.sql.Array;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.sql.Types;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;

import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import jakarta.servlet.http.HttpSession;

/**
 * Feature: 建立預約, 查看預約, 修改預約, 取消預約, 交付確認
 * spec/features/建立預約.feature
 * spec/features/查看預約.feature
 * spec/features/修改預約.feature
 * spec/features/取消預約.feature
 * spec/features/交付確認.feature
 */
public class AppointmentServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        String path = req.getPathInfo();

        if (path == null || path.equals("/")) {
            listAppointments(req, resp, role, userId);
        } else if (path.matches("/\\d+")) {
            getAppointment(resp, Integer.parseInt(path.substring(1)), role, userId);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");

        // Rule: 訪客未登入不可建立預約
        // Rule: 美容師不可建立預約
        if ("Groomer".equals(role)) {
            JsonUtil.error(resp, 403, "美容師不可建立預約"); return;
        }

        createAppointment(req, resp, role, userId);
    }

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        String path = req.getPathInfo();

        if (path != null && path.matches("/\\d+/cancel")) {
            int apptId = Integer.parseInt(path.split("/")[1]);
            cancelAppointment(req, resp, apptId, role, userId);
        } else if (path != null && path.matches("/\\d+/items/\\d+/cancel")) {
            String[] parts = path.split("/");
            int apptId = Integer.parseInt(parts[1]);
            int itemId = Integer.parseInt(parts[3]);
            cancelAppointmentItem(req, resp, apptId, itemId, role, userId);
        } else if (path != null && path.matches("/\\d+/items/\\d+")) {
            String[] parts = path.split("/");
            int apptId = Integer.parseInt(parts[1]);
            int itemId = Integer.parseInt(parts[3]);
            modifyAppointmentItem(req, resp, apptId, itemId, role, userId);
        } else if (path != null && path.matches("/\\d+/deliver")) {
            int apptId = Integer.parseInt(path.split("/")[1]);
            deliverAppointment(req, resp, apptId, role, userId);
        } else if (path != null && path.matches("/\\d+/confirm-accept")) {
            int apptId = Integer.parseInt(path.split("/")[1]);
            acceptReassignment(req, resp, apptId, role, userId);
        } else if (path != null && path.matches("/\\d+/confirm-cancel")) {
            int apptId = Integer.parseInt(path.split("/")[1]);
            cancelByReassignment(req, resp, apptId, role, userId);
        } else if (path != null && path.matches("/\\d+")) {
            int apptId = Integer.parseInt(path.substring(1));
            modifyAppointment(req, resp, apptId, role, userId);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    /**
     * Feature: 查看預約
     * Rule: 會員可查看自己的未來預約清單
     * Rule: 會員可查看自己的歷史預約紀錄
     * Rule: 會員不可查看他人的預約
     * Rule: 櫃檯人員與管理員可查看所有預約
     */
    private void listAppointments(HttpServletRequest req, HttpServletResponse resp, String role, int userId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps;
            String filterStatus = req.getParameter("status");
            String filterType = req.getParameter("type"); // "upcoming" or "history"

            if ("Member".equals(role)) {
                // Rule: 會員只可查看自己的預約
                String sql = "SELECT a.*, p.name as pet_name, p.pet_type, u.name as member_name, u.phone as member_phone FROM appointments a " +
                    "JOIN pets p ON a.pet_id = p.id JOIN users u ON a.member_user_id = u.id " +
                    "WHERE a.member_user_id = ? ";
                if ("upcoming".equals(filterType)) {
                    // 管理預約：顯示尚未交付或未付款者，排除「已完成且已付款」與「已取消」
                    sql += "AND NOT (a.status = '已完成' AND a.payment_status = '已付款') AND a.status <> '已取消' ";
                } else if ("history".equals(filterType)) {
                    // 歷史紀錄：已完成且已付款，或已取消
                    sql += "AND ((a.status = '已完成' AND a.payment_status = '已付款') OR a.status = '已取消') ";
                }
                sql += "ORDER BY a.created_at DESC";
                ps = conn.prepareStatement(sql);
                ps.setInt(1, userId);
            } else if (List.of("Front Desk", "Administrator", "Groomer").contains(role)) {
                String filterPaymentStatus = req.getParameter("payment_status");
                String query = req.getParameter("q"); // 預約編號 / 會員姓名 / 會員電話

                String sql = "SELECT a.*, p.name as pet_name, p.pet_type, u.name as member_name, u.phone as member_phone FROM appointments a " +
                    "JOIN pets p ON a.pet_id = p.id JOIN users u ON a.member_user_id = u.id ";
                List<String> conds = new ArrayList<>();
                List<Object> params = new ArrayList<>();
                if (filterStatus != null) {
                    conds.add("a.status = ?");
                    params.add(filterStatus);
                }
                if (filterPaymentStatus != null) {
                    conds.add("a.payment_status = ?");
                    params.add(filterPaymentStatus);
                }
                if (query != null && !query.isBlank()) {
                    String like = "%" + query + "%";
                    conds.add("(a.appointment_no ILIKE ? OR u.name ILIKE ? OR u.phone LIKE ?)");
                    params.add(like); params.add(like); params.add(like);
                }
                if (!conds.isEmpty()) sql += "WHERE " + String.join(" AND ", conds) + " ";
                sql += "ORDER BY a.created_at DESC";
                ps = conn.prepareStatement(sql);
                for (int i = 0; i < params.size(); i++) ps.setObject(i+1, params.get(i));
            } else {
                JsonUtil.error(resp, 403, "無權限"); return;
            }

            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) list.add(apptRowToMap(rs));
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 查看預約
     * Rule: 會員可查看預約的預計費用
     * Rule: 會員不可查看他人的預約
     * Rule: 管理員可查看單筆預約詳細
     */
    private void getAppointment(HttpServletResponse resp, int apptId, String role, int userId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT a.*, p.name as pet_name, p.pet_type, p.has_special_needs, u.name as member_name FROM appointments a " +
                "JOIN pets p ON a.pet_id = p.id JOIN users u ON a.member_user_id = u.id WHERE a.id = ?");
            ps.setInt(1, apptId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            // Rule: 會員不可查看他人的預約
            if ("Member".equals(role) && rs.getInt("member_user_id") != userId) {
                JsonUtil.error(resp, 403, "無法查看他人預約"); return;
            }

            Map<String, Object> appt = apptRowToMap(rs);

            // Get service items
            PreparedStatement itemPs = conn.prepareStatement(
                "SELECT asi.*, s.name as service_name, s.price, s.service_type, u.name as groomer_name FROM appointment_service_items asi " +
                "JOIN services s ON asi.service_id = s.id LEFT JOIN users u ON asi.assigned_groomer_id = u.id " +
                "WHERE asi.appointment_id = ? ORDER BY asi.start_at NULLS LAST, asi.id");
            itemPs.setInt(1, apptId);
            ResultSet itemRs = itemPs.executeQuery();
            List<Map<String, Object>> items = new ArrayList<>();
            while (itemRs.next()) {
                Map<String, Object> item = new HashMap<>();
                item.put("id", itemRs.getInt("id"));
                item.put("serviceId", itemRs.getInt("service_id"));
                item.put("serviceName", itemRs.getString("service_name"));
                item.put("serviceType", itemRs.getString("service_type"));
                item.put("price", itemRs.getInt("price"));
                item.put("assignedGroomerId", itemRs.getObject("assigned_groomer_id"));
                item.put("groomerName", itemRs.getString("groomer_name"));
                item.put("itemStatus", itemRs.getString("item_status"));
                item.put("startAt", itemRs.getObject("start_at"));
                item.put("endAt", itemRs.getObject("end_at"));
                items.add(item);
            }
            appt.put("serviceItems", items);

            // Get incident reports
            PreparedStatement incPs = conn.prepareStatement(
                "SELECT * FROM incident_reports WHERE appointment_id = ? ORDER BY created_at DESC");
            incPs.setInt(1, apptId);
            ResultSet incRs = incPs.executeQuery();
            List<Map<String, Object>> incidents = new ArrayList<>();
            while (incRs.next()) {
                Map<String, Object> inc = new HashMap<>();
                inc.put("id", incRs.getInt("id"));
                inc.put("severity", incRs.getString("severity"));
                inc.put("content", incRs.getString("content"));
                inc.put("acknowledgedByFrontDesk", incRs.getBoolean("acknowledged_by_front_desk"));
                incidents.add(inc);
            }
            appt.put("incidentReports", incidents);

            JsonUtil.ok(resp, appt);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 建立預約
     * Rule: 預約送出後建立預約紀錄並鎖定對應資源
     * Rule: 旅宿+美容組合預約須先選旅宿區間，再於區間內選美容時段
     * Rule: 旅宿+美容組合預約，若區間內無美容可用時段，提示改期或改為單獨美容
     * Rule: 旅宿+美容組合預約，任一資源鎖定失敗則整筆回滾
     * Rule: 系統依寵物類型自動篩選可用服務項目與時段
     * Rule: 所有預約操作須留存 audit_log
     */
    private void createAppointment(HttpServletRequest req, HttpServletResponse resp, String role, int userId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        String bookingType = (String) body.get("booking_type");
        Object petIdObj = body.get("pet_id");
        String notes = (String) body.get("notes");

        if (bookingType == null || petIdObj == null) {
            JsonUtil.badRequest(resp, "booking_type 與 pet_id 為必填"); return;
        }

        int petId = Integer.parseInt(petIdObj.toString());
        // For member, validate they own the pet
        int memberUserId = userId;

        if ("Front Desk".equals(role) || "Administrator".equals(role)) {
            Object memberObj = body.get("member_user_id");
            if (memberObj != null) memberUserId = Integer.parseInt(memberObj.toString());
        }

        // Parse timestamps
        Long checkInAt = parseLong(body.get("check_in_at"));
        Long checkOutAt = parseLong(body.get("check_out_at"));
        Long legacyServiceAt = parseLong(body.get("service_at"));
        // Legacy groomer_id (used when grooming_items absent): explicit field, then @suffix in service_at
        Object legacyGroomerIdObj = body.get("groomer_id");
        if (legacyGroomerIdObj == null) {
            Object sa = body.get("service_at");
            if (sa != null) {
                String saStr = sa.toString();
                int atIdx = saStr.indexOf('@');
                if (atIdx >= 0) legacyGroomerIdObj = saStr.substring(atIdx + 1);
            }
        }

        // Legacy service_ids (kept for backward compat with old clients)
        List<Integer> serviceIds = new ArrayList<>();
        Object svcIdsObj = body.get("service_ids");
        if (svcIdsObj instanceof List<?> list) {
            for (Object o : list) {
                try { serviceIds.add(Integer.parseInt(o.toString())); } catch (NumberFormatException ignored) {}
            }
        }

        // New: per-occurrence grooming items.
        // Each entry: { service_id, service_at, groomer_id }. groomer_id may be 0/null → random assignment later.
        List<Map<String, Object>> groomingItems = new ArrayList<>();
        Object giObj = body.get("grooming_items");
        if (giObj instanceof List<?> giList) {
            for (Object o : giList) {
                if (o instanceof Map<?, ?> m) {
                    Map<String, Object> entry = new HashMap<>();
                    for (Map.Entry<?, ?> e : m.entrySet()) entry.put(e.getKey().toString(), e.getValue());
                    groomingItems.add(entry);
                }
            }
        }
        // New: single lodging service id (preferred over deriving from service_ids list)
        Integer lodgingServiceId = null;
        Object lodgingSidObj = body.get("lodging_service_id");
        if (lodgingSidObj != null) {
            try {
                int v = Integer.parseInt(lodgingSidObj.toString());
                if (v > 0) lodgingServiceId = v;
            } catch (NumberFormatException ignored) {}
        }
        // Whether to use the new flow at all
        boolean useNewFlow = !groomingItems.isEmpty() || lodgingServiceId != null;

        try (Connection conn = DatabasePool.getConnection()) {
            conn.setAutoCommit(false);
            try {
                // Validate pet belongs to member
                PreparedStatement petPs = conn.prepareStatement("SELECT owner_user_id, pet_type FROM pets WHERE id = ?");
                petPs.setInt(1, petId);
                ResultSet petRs = petPs.executeQuery();
                if (!petRs.next()) { conn.rollback(); JsonUtil.notFound(resp); return; }
                if ("Member".equals(role) && petRs.getInt("owner_user_id") != userId) {
                    conn.rollback(); JsonUtil.error(resp, 403, "只能為自己的寵物預約"); return;
                }
                String petType = petRs.getString("pet_type");

                // Validate booking type
                if (!List.of("旅宿", "美容", "旅宿+美容").contains(bookingType)) {
                    conn.rollback(); JsonUtil.badRequest(resp, "booking_type 不合法"); return;
                }

                // ── Normalize the work into a uniform set of "items to create" ──
                // We build two lists regardless of which payload shape arrived:
                //   - lodgingSvcId (optional): one lodging service to book at [checkInAt, checkOutAt]
                //   - groomingPlan: List of (serviceId, serviceAt, groomerId-or-null) to create one row each
                Integer lodgingSvcId = null;
                List<Object[]> groomingPlan = new ArrayList<>(); // [serviceId, serviceAt(Long), groomerId(Integer-or-null)]

                if (useNewFlow) {
                    lodgingSvcId = lodgingServiceId;
                    for (Map<String, Object> gi : groomingItems) {
                        Object sidO = gi.get("service_id");
                        Long sa = parseLong(gi.get("service_at"));
                        if (sidO == null || sa == null) continue;
                        int sid = Integer.parseInt(sidO.toString());
                        Integer gid = null;
                        Object gidO = gi.get("groomer_id");
                        if (gidO != null) {
                            try {
                                int v = Integer.parseInt(gidO.toString());
                                if (v > 0) gid = v;
                            } catch (NumberFormatException ignored) {}
                        }
                        groomingPlan.add(new Object[]{ sid, sa, gid });
                    }
                } else {
                    // Legacy: derive lodgingSvcId / groomingPlan from service_ids + flat service_at + flat groomer_id
                    Integer legacyGroomerId = null;
                    if (legacyGroomerIdObj != null) {
                        try {
                            int v = Integer.parseInt(legacyGroomerIdObj.toString());
                            if (v > 0) legacyGroomerId = v;
                        } catch (NumberFormatException ignored) {}
                    }
                    for (int sid : serviceIds) {
                        PreparedStatement tps = conn.prepareStatement("SELECT service_type FROM services WHERE id = ?");
                        tps.setInt(1, sid);
                        ResultSet trs = tps.executeQuery();
                        if (!trs.next()) continue;
                        String st = trs.getString("service_type");
                        if ("旅宿".equals(st)) lodgingSvcId = sid;
                        else if (legacyServiceAt != null) groomingPlan.add(new Object[]{ sid, legacyServiceAt, legacyGroomerId });
                    }
                }

                // Compute estimated fee = lodging × nights + sum(grooming prices)
                int estimatedFee = 0;
                long oneDayMs = 86_400_000L;
                long nights = (checkInAt != null && checkOutAt != null)
                    ? Math.max(1L, Math.round((checkOutAt - checkInAt) / (double) oneDayMs))
                    : 0L;
                if (lodgingSvcId != null) {
                    PreparedStatement lps = conn.prepareStatement("SELECT price FROM services WHERE id = ?");
                    lps.setInt(1, lodgingSvcId);
                    ResultSet lrs = lps.executeQuery();
                    if (lrs.next()) estimatedFee += lrs.getInt("price") * Math.max(1L, nights);
                }
                if (!groomingPlan.isEmpty()) {
                    List<Integer> gsids = new ArrayList<>();
                    for (Object[] o : groomingPlan) gsids.add((Integer) o[0]);
                    PreparedStatement feePs = conn.prepareStatement(
                        "SELECT id, price FROM services WHERE id = ANY(?)");
                    Array arr = conn.createArrayOf("integer", gsids.toArray());
                    feePs.setArray(1, arr);
                    ResultSet feeRs = feePs.executeQuery();
                    Map<Integer, Integer> priceById = new HashMap<>();
                    while (feeRs.next()) priceById.put(feeRs.getInt("id"), feeRs.getInt("price"));
                    for (Object[] o : groomingPlan) {
                        Integer p = priceById.get((Integer) o[0]);
                        if (p != null) estimatedFee += p;
                    }
                }

                // Generate appointment number
                String apptNo = "APT-" + System.currentTimeMillis();
                long now = System.currentTimeMillis();

                // First grooming time is stored on the appointment row for backward-compat read paths
                Long primaryServiceAt = groomingPlan.isEmpty() ? null : (Long) groomingPlan.get(0)[1];

                // Create appointment
                PreparedStatement insertAppt = conn.prepareStatement(
                    "INSERT INTO appointments (appointment_no, member_user_id, pet_id, booking_type, status, payment_status, " +
                    "estimated_fee, check_in_at, check_out_at, service_at, notes, created_by, created_at, updated_at) " +
                    "VALUES (?, ?, ?, ?, '待服務', '待付款', ?, ?, ?, ?, ?, ?, ?, ?)",
                    Statement.RETURN_GENERATED_KEYS);
                insertAppt.setString(1, apptNo);
                insertAppt.setInt(2, memberUserId);
                insertAppt.setInt(3, petId);
                insertAppt.setString(4, bookingType);
                insertAppt.setInt(5, estimatedFee);
                if (checkInAt != null) insertAppt.setLong(6, checkInAt); else insertAppt.setNull(6, Types.BIGINT);
                if (checkOutAt != null) insertAppt.setLong(7, checkOutAt); else insertAppt.setNull(7, Types.BIGINT);
                if (primaryServiceAt != null) insertAppt.setLong(8, primaryServiceAt); else insertAppt.setNull(8, Types.BIGINT);
                insertAppt.setString(9, notes);
                insertAppt.setInt(10, userId);
                insertAppt.setLong(11, now);
                insertAppt.setLong(12, now);
                insertAppt.executeUpdate();

                ResultSet keys = insertAppt.getGeneratedKeys();
                keys.next();
                int apptId = keys.getInt(1);

                // ── Lodging: one item + one room lock (if any) ──
                if (lodgingSvcId != null && checkInAt != null && checkOutAt != null) {
                    PreparedStatement itemPs = conn.prepareStatement(
                        "INSERT INTO appointment_service_items (appointment_id, service_id, assigned_groomer_id, start_at, end_at, item_status) " +
                        "VALUES (?, ?, NULL, ?, ?, '待服務')");
                    itemPs.setInt(1, apptId);
                    itemPs.setInt(2, lodgingSvcId);
                    itemPs.setLong(3, checkInAt);
                    itemPs.setLong(4, checkOutAt);
                    itemPs.executeUpdate();

                    // Rule (FR-AD-07): 篩除被「房間維修」或「場館公休」覆蓋的房間
                    PreparedStatement roomPs = conn.prepareStatement(
                        "SELECT id FROM lodging_rooms WHERE pet_type_scope = ? AND is_active = true " +
                        "AND id NOT IN (SELECT resource_id FROM resource_locks WHERE lock_type = 'room' " +
                        "AND deleted_at IS NULL AND start_at < ? AND end_at > ?) " +
                        "AND NOT EXISTS (SELECT 1 FROM resource_closures c WHERE c.cancelled_at IS NULL " +
                        "  AND c.start_at < ? AND c.end_at > ? " +
                        "  AND (c.target_kind = 'all' OR (c.target_kind = 'lodging_room' AND c.target_id = lodging_rooms.id))) " +
                        "LIMIT 1");
                    roomPs.setString(1, petType);
                    roomPs.setLong(2, checkOutAt);
                    roomPs.setLong(3, checkInAt);
                    roomPs.setLong(4, checkOutAt);
                    roomPs.setLong(5, checkInAt);
                    ResultSet roomRs = roomPs.executeQuery();
                    if (!roomRs.next()) {
                        conn.rollback();
                        JsonUtil.error(resp, 409, "旅宿資源在該時段無可用房間（或場館公休 / 維修中）"); return;
                    }
                    int roomId = roomRs.getInt("id");
                    long roomLockEnd = checkOutAt + 30L * 60L * 1000L; // 30-min cleaning buffer after checkout
                    PreparedStatement lockPs = conn.prepareStatement(
                        "INSERT INTO resource_locks (lock_type, resource_id, appointment_id, start_at, end_at, created_at) VALUES ('room', ?, ?, ?, ?, ?)");
                    lockPs.setInt(1, roomId);
                    lockPs.setInt(2, apptId);
                    lockPs.setLong(3, checkInAt);
                    lockPs.setLong(4, roomLockEnd);
                    lockPs.setLong(5, now);
                    lockPs.executeUpdate();
                }

                // ── Grooming: one item + one groomer lock per row ──
                for (Object[] row : groomingPlan) {
                    int svcId = (Integer) row[0];
                    long svcAt = (Long) row[1];
                    Integer groomerId = (Integer) row[2];

                    // Resolve duration
                    PreparedStatement durPs = conn.prepareStatement("SELECT duration_min FROM services WHERE id = ?");
                    durPs.setInt(1, svcId);
                    ResultSet durRs = durPs.executeQuery();
                    long durationMs = durRs.next() ? durRs.getInt("duration_min") * 60_000L : 3_600_000L;
                    long endMs = svcAt + durationMs;
                    long lockEndMs = endMs + 30L * 60L * 1000L; // 30-min cleaning buffer

                    // Rule (FR-AD-07): 篩除被「美容師請假」或「場館公休」覆蓋的美容師
                    if (groomerId == null) {
                        PreparedStatement pickPs = conn.prepareStatement(
                            "SELECT DISTINCT u.id FROM users u " +
                            "JOIN groomer_services gs ON u.id = gs.groomer_user_id AND gs.service_id = ? " +
                            "WHERE u.role = 'Groomer' AND u.account_status = '啟用' " +
                            "AND u.id NOT IN (SELECT resource_id FROM resource_locks WHERE lock_type = 'groomer' " +
                            "  AND deleted_at IS NULL AND start_at < ? AND end_at > ?) " +
                            "AND NOT EXISTS (SELECT 1 FROM resource_closures c WHERE c.cancelled_at IS NULL " +
                            "  AND c.start_at < ? AND c.end_at > ? " +
                            "  AND (c.target_kind = 'all' OR (c.target_kind = 'groomer' AND c.target_id = u.id))) " +
                            "LIMIT 1");
                        pickPs.setInt(1, svcId);
                        pickPs.setLong(2, lockEndMs);
                        pickPs.setLong(3, svcAt);
                        pickPs.setLong(4, lockEndMs);
                        pickPs.setLong(5, svcAt);
                        ResultSet pickRs = pickPs.executeQuery();
                        if (!pickRs.next()) {
                            conn.rollback();
                            JsonUtil.error(resp, 409, "該美容服務在所選時段沒有可用美容師（或公休 / 請假中）"); return;
                        }
                        groomerId = pickRs.getInt(1);
                    } else {
                        PreparedStatement checkLock = conn.prepareStatement(
                            "SELECT id FROM resource_locks WHERE lock_type = 'groomer' AND resource_id = ? " +
                            "AND deleted_at IS NULL AND start_at < ? AND end_at > ?");
                        checkLock.setInt(1, groomerId);
                        checkLock.setLong(2, lockEndMs);
                        checkLock.setLong(3, svcAt);
                        if (checkLock.executeQuery().next()) {
                            conn.rollback();
                            JsonUtil.error(resp, 409, "美容師在該時段已有預約"); return;
                        }
                        // Rule (FR-AD-07): 指定美容師時也檢查公休 / 請假
                        PreparedStatement closurePs = conn.prepareStatement(
                            "SELECT id FROM resource_closures WHERE cancelled_at IS NULL " +
                            "AND start_at < ? AND end_at > ? " +
                            "AND (target_kind = 'all' OR (target_kind = 'groomer' AND target_id = ?))");
                        closurePs.setLong(1, lockEndMs);
                        closurePs.setLong(2, svcAt);
                        closurePs.setInt(3, groomerId);
                        if (closurePs.executeQuery().next()) {
                            conn.rollback();
                            JsonUtil.error(resp, 409, "該時段為公休或美容師請假"); return;
                        }
                    }

                    // Insert item
                    PreparedStatement itemPs = conn.prepareStatement(
                        "INSERT INTO appointment_service_items (appointment_id, service_id, assigned_groomer_id, start_at, end_at, item_status) " +
                        "VALUES (?, ?, ?, ?, ?, '待服務')");
                    itemPs.setInt(1, apptId);
                    itemPs.setInt(2, svcId);
                    itemPs.setInt(3, groomerId);
                    itemPs.setLong(4, svcAt);
                    itemPs.setLong(5, endMs);
                    itemPs.executeUpdate();

                    // Insert groomer lock
                    PreparedStatement groomerLock = conn.prepareStatement(
                        "INSERT INTO resource_locks (lock_type, resource_id, appointment_id, start_at, end_at, created_at) VALUES ('groomer', ?, ?, ?, ?, ?)");
                    groomerLock.setInt(1, groomerId);
                    groomerLock.setInt(2, apptId);
                    groomerLock.setLong(3, svcAt);
                    groomerLock.setLong(4, lockEndMs);
                    groomerLock.setLong(5, now);
                    groomerLock.executeUpdate();
                }

                // Rule: 所有預約操作須留存 audit_log
                UserServlet.insertAuditLog(conn, userId, "建立預約", "appointments", apptId,
                    null, "{\"appointment_no\":\"" + apptNo + "\",\"status\":\"待服務\"}");

                conn.commit();
                JsonUtil.created(resp, Map.of(
                    "appointmentId", apptId,
                    "appointmentNo", apptNo,
                    "status", "待服務",
                    "bookingType", bookingType,
                    "estimatedFee", estimatedFee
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
     * Feature: 修改預約
     * Rule: 會員距服務開始 > 24h 可修改預約
     * Rule: 會員距服務開始 <= 24h 不可自助修改預約
    * Rule: 櫃檯可不受 24h 限制修改預約，但須在服務開始前，並記錄操作人員
    * Rule: 管理員可不受 24h 限制修改預約，但須在服務開始前，並記錄操作人員
     * Rule: 修改預約時若新資源鎖定因並發衝突失敗，整筆修改回滾，舊鎖保留
     * Rule: 美容師不可修改預約
     * Rule: 所有修改預約操作須留存 audit_log
     */
    private void modifyAppointment(HttpServletRequest req, HttpServletResponse resp, int apptId, String role, int userId) throws IOException {
        // Rule: 美容師不可修改預約
        if ("Groomer".equals(role)) {
            JsonUtil.error(resp, 403, "美容師不可修改預約"); return;
        }

        Map<String, Object> body = JsonUtil.readBody(req);

        // Rule: 禁止修改 booking_type 和 pet_id
        if (body.containsKey("booking_type") || body.containsKey("pet_id")) {
            JsonUtil.badRequest(resp, "不可修改服務類型或寵物"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT * FROM appointments WHERE id = ?");
            ps.setInt(1, apptId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            // Rule: 會員不可修改他人預約
            if ("Member".equals(role) && rs.getInt("member_user_id") != userId) {
                JsonUtil.error(resp, 403, "無法修改他人預約"); return;
            }

            String status = rs.getString("status");
            // Rule (FR-AD-07-A): 「待客戶確認」狀態僅櫃檯 / 管理員可代客戶修改（會員須走 confirm-accept / confirm-cancel）
            boolean isPendingConfirm = "待客戶確認".equals(status);
            boolean isWaitingService = "待服務".equals(status);
            if (!isWaitingService && !isPendingConfirm) {
                JsonUtil.badRequest(resp, "只有「待服務」或「待客戶確認」狀態的預約可修改"); return;
            }
            if (isPendingConfirm && "Member".equals(role)) {
                JsonUtil.error(resp, 403, "「待客戶確認」狀態請使用「接受新安排」或「取消預約」按鈕；如需改期請聯繫櫃檯"); return;
            }

            // Rule: 會員距服務開始 > 24h 可修改預約
            if ("Member".equals(role)) {
                long serviceTime = getServiceStartTime(rs);
                long now = System.currentTimeMillis();
                long diffHours = (serviceTime - now) / 3600000;
                if (diffHours <= 24) {
                    JsonUtil.error(resp, 403, "距服務開始不足 24 小時，無法自助修改，請聯繫門市"); return;
                }
            }

            String beforeJson = apptToJson(rs);

            // 美容時段請改走 per-item endpoint
            if (body.containsKey("service_at")) {
                JsonUtil.badRequest(resp, "美容時段請改用 PUT /appointments/{id}/items/{itemId} 逐筆修改"); return;
            }

            conn.setAutoCommit(false);
            try {
                StringBuilder sql = new StringBuilder("UPDATE appointments SET updated_at = ?");
                List<Object> params = new ArrayList<>();
                params.add(System.currentTimeMillis());

                Long newCheckInAt = parseLong(body.get("check_in_at"));
                Long newCheckOutAt = parseLong(body.get("check_out_at"));

                if (newCheckInAt != null) { sql.append(", check_in_at = ?"); params.add(newCheckInAt); }
                if (newCheckOutAt != null) { sql.append(", check_out_at = ?"); params.add(newCheckOutAt); }
                if (body.containsKey("notes")) { sql.append(", notes = ?"); params.add(body.get("notes")); }

                sql.append(" WHERE id = ?");
                params.add(apptId);

                PreparedStatement update = conn.prepareStatement(sql.toString());
                for (int i = 0; i < params.size(); i++) update.setObject(i + 1, params.get(i));
                update.executeUpdate();

                // If lodging window changed, refresh the room lock to match (with +30 min cleaning buffer).
                if (newCheckInAt != null || newCheckOutAt != null) {
                    // Need both effective endpoints
                    long effectiveCi = newCheckInAt != null ? newCheckInAt : rs.getLong("check_in_at");
                    long effectiveCo = newCheckOutAt != null ? newCheckOutAt : rs.getLong("check_out_at");
                    long newRoomLockEnd = effectiveCo + 30L * 60L * 1000L;

                    // Sync item row
                    PreparedStatement updItem = conn.prepareStatement(
                        "UPDATE appointment_service_items SET start_at = ?, end_at = ? " +
                        "WHERE appointment_id = ? AND service_id IN (SELECT id FROM services WHERE service_type = '旅宿')");
                    updItem.setLong(1, effectiveCi);
                    updItem.setLong(2, effectiveCo);
                    updItem.setInt(3, apptId);
                    updItem.executeUpdate();

                    // Find current room lock to check conflict at new times (excluding self)
                    PreparedStatement curLockPs = conn.prepareStatement(
                        "SELECT resource_id FROM resource_locks WHERE appointment_id = ? AND lock_type = 'room' AND deleted_at IS NULL LIMIT 1");
                    curLockPs.setInt(1, apptId);
                    ResultSet curLockRs = curLockPs.executeQuery();
                    if (curLockRs.next()) {
                        int roomId = curLockRs.getInt(1);
                        PreparedStatement conflictPs = conn.prepareStatement(
                            "SELECT id FROM resource_locks WHERE lock_type = 'room' AND resource_id = ? " +
                            "AND deleted_at IS NULL AND appointment_id != ? AND start_at < ? AND end_at > ?");
                        conflictPs.setInt(1, roomId);
                        conflictPs.setInt(2, apptId);
                        conflictPs.setLong(3, newRoomLockEnd);
                        conflictPs.setLong(4, effectiveCi);
                        if (conflictPs.executeQuery().next()) {
                            conn.rollback();
                            JsonUtil.error(resp, 409, "新住宿時段與其他預約衝突"); return;
                        }
                        PreparedStatement updLock = conn.prepareStatement(
                            "UPDATE resource_locks SET start_at = ?, end_at = ? " +
                            "WHERE appointment_id = ? AND lock_type = 'room' AND deleted_at IS NULL");
                        updLock.setLong(1, effectiveCi);
                        updLock.setLong(2, newRoomLockEnd);
                        updLock.setInt(3, apptId);
                        updLock.executeUpdate();
                    }
                }

                // Rule (FR-AD-07-A): 若原為「待客戶確認」，修改成功代表櫃檯 / 管理員代客戶接受改期，推回「待服務」
                if (isPendingConfirm) {
                    PreparedStatement clearPending = conn.prepareStatement(
                        "UPDATE appointments SET status = '待服務', pending_since = NULL WHERE id = ?");
                    clearPending.setInt(1, apptId);
                    clearPending.executeUpdate();
                }

                // Rule: 所有修改預約操作須留存 audit_log
                String afterJson = String.format(
                    "{\"check_in_at\":%s,\"check_out_at\":%s,\"context\":\"%s\"}",
                    newCheckInAt, newCheckOutAt,
                    isPendingConfirm ? "after_pending_confirm" : "normal");
                UserServlet.insertAuditLog(conn, userId, "修改預約", "appointments", apptId,
                    beforeJson, afterJson);

                conn.commit();
                JsonUtil.ok(resp, Map.of("appointmentId", apptId, "message", "修改成功"));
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
     * Feature: 取消預約
     * Rule: 會員距服務開始 > 24h 可取消預約
     * Rule: 會員距服務開始 <= 24h 不可自助取消預約
    * Rule: 櫃檯可不受 24h 限制取消預約，但須在服務開始前，並記錄操作人員
    * Rule: 管理員可不受 24h 限制取消預約，但須在服務開始前，並記錄操作人員
    * Rule: 服務進行中不可取消預約
     * Rule: 美容師不可取消預約
     * Rule: 所有取消預約操作須留存 audit_log
     */
    private void cancelAppointment(HttpServletRequest req, HttpServletResponse resp, int apptId, String role, int userId) throws IOException {
        // Rule: 美容師不可取消預約
        if ("Groomer".equals(role)) {
            JsonUtil.error(resp, 403, "美容師不可取消預約"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement("SELECT * FROM appointments WHERE id = ?");
            ps.setInt(1, apptId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            // Rule: 會員只能取消自己的預約
            if ("Member".equals(role) && rs.getInt("member_user_id") != userId) {
                JsonUtil.error(resp, 403, "無法取消他人預約"); return;
            }

            String status = rs.getString("status");
            if ("已取消".equals(status)) {
                JsonUtil.badRequest(resp, "預約已取消"); return;
            }
            // Rule (FR-AD-07-A): 「待客戶確認」狀態同樣可取消；對會員仍走 confirm-cancel（前端按鈕對應不同 endpoint），
            // 但若櫃檯 / 管理員從一般「取消」入口操作此狀態的預約，亦應允許（與 confirm-cancel 等價）
            boolean isPendingConfirm = "待客戶確認".equals(status);
            boolean isWaitingService = "待服務".equals(status);
            if (!isWaitingService && !isPendingConfirm) {
                JsonUtil.badRequest(resp, "只有「待服務」或「待客戶確認」狀態的預約可取消"); return;
            }
            if (isPendingConfirm && "Member".equals(role)) {
                JsonUtil.error(resp, 403, "「待客戶確認」狀態請使用「取消預約」按鈕（confirm-cancel）"); return;
            }

            // Rule: 會員距服務開始 <= 24h 不可自助取消（「待客戶確認」由 confirm-cancel 處理，不受此限）
            if ("Member".equals(role)) {
                long serviceTime = getServiceStartTime(rs);
                long now = System.currentTimeMillis();
                long diffHours = (serviceTime - now) / 3600000;
                if (diffHours <= 24) {
                    JsonUtil.error(resp, 403, "距服務開始不足 24 小時，無法自助取消，請聯繫門市"); return;
                }
            }

            String beforeJson = apptToJson(rs);

            conn.setAutoCommit(false);
            try {
                long now = System.currentTimeMillis();

                // Update appointment status
                PreparedStatement cancel = conn.prepareStatement(
                    "UPDATE appointments SET status = '已取消', updated_at = ? WHERE id = ?");
                cancel.setLong(1, now);
                cancel.setInt(2, apptId);
                cancel.executeUpdate();

                // Cancel service items
                PreparedStatement cancelItems = conn.prepareStatement(
                    "UPDATE appointment_service_items SET item_status = '已取消' WHERE appointment_id = ? AND item_status != '已取消'");
                cancelItems.setInt(1, apptId);
                cancelItems.executeUpdate();

                // Soft-delete resource locks
                PreparedStatement deleteLocks = conn.prepareStatement(
                    "UPDATE resource_locks SET deleted_at = ? WHERE appointment_id = ? AND deleted_at IS NULL");
                deleteLocks.setLong(1, now);
                deleteLocks.setInt(2, apptId);
                deleteLocks.executeUpdate();

                // Rule: 所有取消預約操作須留存 audit_log
                UserServlet.insertAuditLog(conn, userId, "取消預約", "appointments", apptId,
                    beforeJson, "{\"status\":\"已取消\"}");

                conn.commit();
                JsonUtil.ok(resp, Map.of("appointmentId", apptId, "status", "已取消"));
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
     * Feature: 取消單筆服務項目（多時段預約中個別取消）
     * Rule: 僅 item_status = '待服務' 的 item 可取消
     * Rule: 取消後該 item 的 resource_lock 一併軟刪除，使該時段資源可被重新預約
     * Rule: 取消待服務項目不涉退款（付款於服務完成後櫃檯收銀），僅重算 appointments.estimated_fee
     * Rule: 若取消的是最後一筆未取消 item，整筆預約自動轉為「已取消」
     * Rule: 美容師不可取消；會員只能取消自己預約的 item；前台/管理員可代為操作
     */
    private void cancelAppointmentItem(HttpServletRequest req, HttpServletResponse resp,
                                       int apptId, int itemId, String role, int userId) throws IOException {
        if ("Groomer".equals(role)) { JsonUtil.error(resp, 403, "美容師不可取消預約項目"); return; }

        try (Connection conn = DatabasePool.getConnection()) {
            // Verify appointment exists and ownership
            PreparedStatement apptPs = conn.prepareStatement(
                "SELECT member_user_id, status, estimated_fee FROM appointments WHERE id = ?");
            apptPs.setInt(1, apptId);
            ResultSet apptRs = apptPs.executeQuery();
            if (!apptRs.next()) { JsonUtil.notFound(resp); return; }
            int memberId = apptRs.getInt("member_user_id");
            String apptStatus = apptRs.getString("status");
            int currentFee = apptRs.getInt("estimated_fee");
            if ("Member".equals(role) && memberId != userId) {
                JsonUtil.error(resp, 403, "無法取消他人預約項目"); return;
            }
            if ("已取消".equals(apptStatus)) {
                JsonUtil.badRequest(resp, "整筆預約已取消，無法操作個別項目"); return;
            }

            // Fetch the item
            PreparedStatement itemPs = conn.prepareStatement(
                "SELECT asi.id, asi.service_id, asi.item_status, asi.start_at, s.price " +
                "FROM appointment_service_items asi JOIN services s ON s.id = asi.service_id " +
                "WHERE asi.id = ? AND asi.appointment_id = ?");
            itemPs.setInt(1, itemId);
            itemPs.setInt(2, apptId);
            ResultSet itemRs = itemPs.executeQuery();
            if (!itemRs.next()) { JsonUtil.notFound(resp); return; }
            String itemStatus = itemRs.getString("item_status");
            long itemStart = itemRs.getLong("start_at");
            int itemPrice = itemRs.getInt("price");
            if (!"待服務".equals(itemStatus)) {
                JsonUtil.badRequest(resp, "僅待服務的項目可取消"); return;
            }
            // Member can't self-cancel within 24h
            if ("Member".equals(role)) {
                long diffHours = (itemStart - System.currentTimeMillis()) / 3600000;
                if (diffHours <= 24) {
                    JsonUtil.error(resp, 403, "距服務開始不足 24 小時，無法自助取消，請聯繫門市"); return;
                }
            }

            conn.setAutoCommit(false);
            try {
                long now = System.currentTimeMillis();

                // Mark item cancelled
                PreparedStatement upd = conn.prepareStatement(
                    "UPDATE appointment_service_items SET item_status = '已取消' WHERE id = ?");
                upd.setInt(1, itemId);
                upd.executeUpdate();

                // Soft-delete the matching resource lock for this item (match by appt + start_at)
                PreparedStatement delLock = conn.prepareStatement(
                    "UPDATE resource_locks SET deleted_at = ? " +
                    "WHERE appointment_id = ? AND deleted_at IS NULL AND start_at = ?");
                delLock.setLong(1, now);
                delLock.setInt(2, apptId);
                delLock.setLong(3, itemStart);
                delLock.executeUpdate();

                // 取消已預約項目本身不寫退款紀錄：依現行業務規則，付款只發生在服務完成後於櫃檯收銀，
                // 因此「服務完成前的取消」不會牽涉到任何已付金額，無退款可言。
                // estimated_fee 仍會在下方按未取消項目重算，customer 看到的應收金額即時更新。
                // （若未來實際發生「已付款後又取消」的情境，應由前台手動於收銀流程開立退款。）

                // Recalculate appointment estimated_fee = sum of remaining (not-cancelled) items.
                // 沒有退款邏輯：付款發生在服務完成後，取消待服務項目只是把該項從應付金額移除。
                PreparedStatement recalcPs = conn.prepareStatement(
                    "SELECT COALESCE(SUM(s.price), 0) AS new_fee FROM appointment_service_items asi " +
                    "JOIN services s ON s.id = asi.service_id " +
                    "WHERE asi.appointment_id = ? AND asi.item_status != '已取消'");
                recalcPs.setInt(1, apptId);
                ResultSet recalcRs = recalcPs.executeQuery();
                int newFee = recalcRs.next() ? recalcRs.getInt("new_fee") : 0;
                PreparedStatement updFee = conn.prepareStatement(
                    "UPDATE appointments SET estimated_fee = ?, updated_at = ? WHERE id = ?");
                updFee.setInt(1, newFee);
                updFee.setLong(2, now);
                updFee.setInt(3, apptId);
                updFee.executeUpdate();

                // If no remaining active items, mark whole appointment as cancelled
                PreparedStatement remainPs = conn.prepareStatement(
                    "SELECT COUNT(*) AS remaining FROM appointment_service_items " +
                    "WHERE appointment_id = ? AND item_status != '已取消'");
                remainPs.setInt(1, apptId);
                ResultSet remainRs = remainPs.executeQuery();
                int remaining = remainRs.next() ? remainRs.getInt("remaining") : 0;
                if (remaining == 0) {
                    PreparedStatement cancelAppt = conn.prepareStatement(
                        "UPDATE appointments SET status = '已取消', updated_at = ? WHERE id = ?");
                    cancelAppt.setLong(1, now);
                    cancelAppt.setInt(2, apptId);
                    cancelAppt.executeUpdate();
                }

                UserServlet.insertAuditLog(conn, userId, "取消預約", "appointment_service_items", itemId,
                    "{\"appointment_id\":" + apptId + ",\"prior_fee\":" + currentFee + "}",
                    "{\"item_status\":\"已取消\",\"removed_item_price\":" + itemPrice + ",\"new_fee\":" + newFee + "}");

                conn.commit();
                // 注意：付款在服務完成後才於櫃檯收銀，取消待服務項目不涉及退款。
                // removedItemPrice 僅為被移除項目的原價（供前端說明金額變動），非退款金額。
                JsonUtil.ok(resp, Map.of(
                    "appointmentId", apptId,
                    "itemId", itemId,
                    "removedItemPrice", itemPrice,
                    "newEstimatedFee", newFee,
                    "appointmentCancelled", remaining == 0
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
     * Feature: 修改單筆服務項目（多時段預約中個別修改美容 item 的時間 / 美容師）
     * Body: { service_at: "...", groomer_id: number-or-null }
     * Rule: 不可修改 service_type 或 service_id（取消後重訂）
     * Rule: 僅 item_status = '待服務' 可修改
     * Rule: 旅宿 item 不走此路由（改 appointment-level check_in_at/check_out_at）
     * Rule: 會員距服務開始 ≤ 24h 不可自助修改
     * Rule: 美容師不可修改
     * Rule: 修改後重建該 item 的 groomer lock（含 30 min 緩衝、衝突檢查）
     */
    private void modifyAppointmentItem(HttpServletRequest req, HttpServletResponse resp,
                                       int apptId, int itemId, String role, int userId) throws IOException {
        if ("Groomer".equals(role)) { JsonUtil.error(resp, 403, "美容師不可修改預約"); return; }

        Map<String, Object> body = JsonUtil.readBody(req);
        Long newServiceAt = parseLong(body.get("service_at"));
        Object groomerObj = body.get("groomer_id");
        Integer newGroomerId = null;
        boolean groomerProvided = body.containsKey("groomer_id");
        if (groomerObj != null) {
            try {
                int v = Integer.parseInt(groomerObj.toString());
                if (v > 0) newGroomerId = v;
            } catch (NumberFormatException ignored) {}
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // Verify appointment + item
            PreparedStatement apptPs = conn.prepareStatement(
                "SELECT member_user_id, status FROM appointments WHERE id = ?");
            apptPs.setInt(1, apptId);
            ResultSet apptRs = apptPs.executeQuery();
            if (!apptRs.next()) { JsonUtil.notFound(resp); return; }
            if ("Member".equals(role) && apptRs.getInt("member_user_id") != userId) {
                JsonUtil.error(resp, 403, "無法修改他人預約"); return;
            }
            // Rule (FR-AD-07-A): 「待客戶確認」狀態僅櫃檯 / 管理員可代客戶修改 service item
            String apptStatus = apptRs.getString("status");
            boolean isPendingConfirm = "待客戶確認".equals(apptStatus);
            boolean isWaitingService = "待服務".equals(apptStatus);
            if (!isWaitingService && !isPendingConfirm) {
                JsonUtil.badRequest(resp, "只有「待服務」或「待客戶確認」狀態的預約可修改"); return;
            }
            if (isPendingConfirm && "Member".equals(role)) {
                JsonUtil.error(resp, 403, "「待客戶確認」狀態請使用「接受新安排」或「取消預約」按鈕；如需改期請聯繫櫃檯"); return;
            }

            PreparedStatement itemPs = conn.prepareStatement(
                "SELECT asi.service_id, asi.item_status, asi.start_at, asi.assigned_groomer_id, s.service_type, s.duration_min " +
                "FROM appointment_service_items asi JOIN services s ON s.id = asi.service_id " +
                "WHERE asi.id = ? AND asi.appointment_id = ?");
            itemPs.setInt(1, itemId);
            itemPs.setInt(2, apptId);
            ResultSet itemRs = itemPs.executeQuery();
            if (!itemRs.next()) { JsonUtil.notFound(resp); return; }
            String itemStatus = itemRs.getString("item_status");
            String svcType = itemRs.getString("service_type");
            long durationMs = itemRs.getInt("duration_min") * 60_000L;
            long oldStart = itemRs.getLong("start_at");
            Integer oldGroomer = (Integer) itemRs.getObject("assigned_groomer_id");
            if (!"待服務".equals(itemStatus)) {
                JsonUtil.badRequest(resp, "僅待服務的項目可修改"); return;
            }
            if ("旅宿".equals(svcType)) {
                JsonUtil.badRequest(resp, "旅宿時段請改用 PUT /appointments/{id} 修改 check_in_at / check_out_at"); return;
            }

            // 24h rule
            if ("Member".equals(role)) {
                long target = newServiceAt != null ? newServiceAt : oldStart;
                long diffHours = (target - System.currentTimeMillis()) / 3600000;
                if (diffHours <= 24) {
                    JsonUtil.error(resp, 403, "距服務開始不足 24 小時，無法自助修改，請聯繫門市"); return;
                }
            }

            long finalStart = newServiceAt != null ? newServiceAt : oldStart;
            long finalEnd = finalStart + durationMs;
            long lockEnd = finalEnd + 30L * 60L * 1000L;
            // Determine final groomer: explicit field wins; absent → keep old; null → random pick
            Integer finalGroomer;
            if (!groomerProvided) {
                finalGroomer = oldGroomer;
            } else {
                finalGroomer = newGroomerId; // may still be null → random pick below
            }

            conn.setAutoCommit(false);
            try {
                long now = System.currentTimeMillis();

                // Soft-delete the existing lock for this exact item (match by appt + old start)
                PreparedStatement delLock = conn.prepareStatement(
                    "UPDATE resource_locks SET deleted_at = ? " +
                    "WHERE appointment_id = ? AND lock_type = 'groomer' AND deleted_at IS NULL AND start_at = ?");
                delLock.setLong(1, now);
                delLock.setInt(2, apptId);
                delLock.setLong(3, oldStart);
                delLock.executeUpdate();

                // Resolve groomer
                if (finalGroomer == null) {
                    int svcId = itemRs.getInt("service_id");
                    PreparedStatement pickPs = conn.prepareStatement(
                        "SELECT DISTINCT u.id FROM users u " +
                        "JOIN groomer_services gs ON u.id = gs.groomer_user_id AND gs.service_id = ? " +
                        "WHERE u.role = 'Groomer' AND u.account_status = '啟用' " +
                        "AND u.id NOT IN (SELECT resource_id FROM resource_locks WHERE lock_type = 'groomer' " +
                        "  AND deleted_at IS NULL AND start_at < ? AND end_at > ?) LIMIT 1");
                    pickPs.setInt(1, svcId);
                    pickPs.setLong(2, lockEnd);
                    pickPs.setLong(3, finalStart);
                    ResultSet pickRs = pickPs.executeQuery();
                    if (!pickRs.next()) {
                        conn.rollback();
                        JsonUtil.error(resp, 409, "該服務在所選時段沒有可用美容師"); return;
                    }
                    finalGroomer = pickRs.getInt(1);
                } else {
                    PreparedStatement checkLock = conn.prepareStatement(
                        "SELECT id FROM resource_locks WHERE lock_type = 'groomer' AND resource_id = ? " +
                        "AND deleted_at IS NULL AND start_at < ? AND end_at > ?");
                    checkLock.setInt(1, finalGroomer);
                    checkLock.setLong(2, lockEnd);
                    checkLock.setLong(3, finalStart);
                    if (checkLock.executeQuery().next()) {
                        conn.rollback();
                        JsonUtil.error(resp, 409, "目標時段已被預約，修改失敗"); return;
                    }
                }

                // Update item
                PreparedStatement updItem = conn.prepareStatement(
                    "UPDATE appointment_service_items SET start_at = ?, end_at = ?, assigned_groomer_id = ? WHERE id = ?");
                updItem.setLong(1, finalStart);
                updItem.setLong(2, finalEnd);
                updItem.setInt(3, finalGroomer);
                updItem.setInt(4, itemId);
                updItem.executeUpdate();

                // Create new lock
                PreparedStatement newLock = conn.prepareStatement(
                    "INSERT INTO resource_locks (lock_type, resource_id, appointment_id, start_at, end_at, created_at) " +
                    "VALUES ('groomer', ?, ?, ?, ?, ?)");
                newLock.setInt(1, finalGroomer);
                newLock.setInt(2, apptId);
                newLock.setLong(3, finalStart);
                newLock.setLong(4, lockEnd);
                newLock.setLong(5, now);
                newLock.executeUpdate();

                // Bump appointment's updated_at + sync service_at to the earliest grooming item
                PreparedStatement minPs = conn.prepareStatement(
                    "SELECT MIN(start_at) FROM appointment_service_items asi " +
                    "JOIN services s ON s.id = asi.service_id " +
                    "WHERE asi.appointment_id = ? AND s.service_type = '美容' AND asi.item_status != '已取消'");
                minPs.setInt(1, apptId);
                ResultSet minRs = minPs.executeQuery();
                Long earliest = minRs.next() ? (Long) minRs.getObject(1) : null;
                PreparedStatement updAppt = conn.prepareStatement(
                    "UPDATE appointments SET service_at = ?, updated_at = ? WHERE id = ?");
                if (earliest != null) updAppt.setLong(1, earliest); else updAppt.setNull(1, Types.BIGINT);
                updAppt.setLong(2, now);
                updAppt.setInt(3, apptId);
                updAppt.executeUpdate();

                // Rule (FR-AD-07-A): 若預約原為「待客戶確認」，item 修改成功代表代客戶接受改期，推回「待服務」
                if (isPendingConfirm) {
                    PreparedStatement clearPending = conn.prepareStatement(
                        "UPDATE appointments SET status = '待服務', pending_since = NULL WHERE id = ?");
                    clearPending.setInt(1, apptId);
                    clearPending.executeUpdate();
                }

                UserServlet.insertAuditLog(conn, userId, "修改預約", "appointment_service_items", itemId,
                    "{\"old_start\":" + oldStart + ",\"old_groomer\":" + oldGroomer + "}",
                    String.format("{\"new_start\":%s,\"new_groomer\":%s,\"context\":\"%s\"}",
                        finalStart, finalGroomer,
                        isPendingConfirm ? "after_pending_confirm" : "normal"));

                conn.commit();
                JsonUtil.ok(resp, Map.of(
                    "appointmentId", apptId,
                    "itemId", itemId,
                    "startAt", finalStart,
                    "endAt", finalEnd,
                    "assignedGroomerId", finalGroomer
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
     * Feature: 交付確認
     * Rule: 只有狀態為「服務完成_待交付」的預約可進行交付確認
     * Rule: 若特殊需求未完整達成，交付時提示櫃檯說明
     * Rule: 交付確認後開放會員提交評價
     * Rule: 非櫃檯人員不可執行交付確認
     */
    private void deliverAppointment(HttpServletRequest req, HttpServletResponse resp, int apptId, String role, int userId) throws IOException {
        // Rule: 非櫃檯人員不可執行交付確認
        if (!"Front Desk".equals(role)) {
            JsonUtil.error(resp, 403, "僅櫃檯人員可執行交付確認"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT a.*, p.has_special_needs FROM appointments a JOIN pets p ON a.pet_id = p.id WHERE a.id = ?");
            ps.setInt(1, apptId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            // Rule: 只有狀態為「服務完成_待交付」的預約可進行交付確認
            if (!"服務完成_待交付".equals(rs.getString("status"))) {
                JsonUtil.error(resp, 400, "只有狀態為「服務完成_待交付」的預約可進行交付確認"); return;
            }

            boolean hasSpecialNeeds = rs.getBoolean("has_special_needs");

            // Rule: 若預約有狀態為「未完成_需說明」的特殊需求記錄，交付時提示櫃檯確認
            List<String> unfinishedCategories = new ArrayList<>();
            if (hasSpecialNeeds) {
                PreparedStatement snPs = conn.prepareStatement(
                    "SELECT needs_category FROM appointment_special_needs_statuses " +
                    "WHERE appointment_id = ? AND status = '未完成_需說明'");
                snPs.setInt(1, apptId);
                ResultSet snRs = snPs.executeQuery();
                while (snRs.next()) {
                    unfinishedCategories.add(snRs.getString("needs_category"));
                }
            }

            long now = System.currentTimeMillis();
            PreparedStatement update = conn.prepareStatement(
                "UPDATE appointments SET status = '已完成', updated_at = ? WHERE id = ?");
            update.setLong(1, now);
            update.setInt(2, apptId);
            update.executeUpdate();

            Map<String, Object> result = new HashMap<>();
            result.put("appointmentId", apptId);
            result.put("status", "已完成");
            // Rule: 若特殊需求有「未完成_需說明」項目，提示櫃檯說明
            if (!unfinishedCategories.isEmpty()) {
                result.put("warning", "注意：以下特殊需求項目未完整達成，請向客戶說明：" + String.join("、", unfinishedCategories));
            }

            JsonUtil.ok(resp, result);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: FR-AD-07 客戶接受改派
     * Rule: 預約狀態須為「待客戶確認」
     * Rule: 會員只能操作自己的預約；櫃檯 / 管理員可代操作
     * Effect: status 從「待客戶確認」回到「待服務」
     */
    private void acceptReassignment(HttpServletRequest req, HttpServletResponse resp, int apptId, String role, int userId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            conn.setAutoCommit(false);
            try {
                PreparedStatement ps = conn.prepareStatement("SELECT member_user_id, status FROM appointments WHERE id = ?");
                ps.setInt(1, apptId);
                ResultSet rs = ps.executeQuery();
                if (!rs.next()) { conn.rollback(); JsonUtil.notFound(resp); return; }
                int memberId = rs.getInt("member_user_id");
                String status = rs.getString("status");
                if ("Member".equals(role) && memberId != userId) {
                    conn.rollback(); JsonUtil.error(resp, 403, "只能操作自己的預約"); return;
                }
                if (!"待客戶確認".equals(status)) {
                    conn.rollback(); JsonUtil.error(resp, 400, "預約狀態不是「待客戶確認」"); return;
                }

                long now = System.currentTimeMillis();
                PreparedStatement upd = conn.prepareStatement(
                    "UPDATE appointments SET status = '待服務', pending_since = NULL, updated_at = ? WHERE id = ?");
                upd.setLong(1, now);
                upd.setInt(2, apptId);
                upd.executeUpdate();

                insertAuditLog(conn, userId, "客戶接受改派", "appointments", apptId, null, null);

                conn.commit();
                JsonUtil.ok(resp, Map.of("appointmentId", apptId, "status", "待服務"));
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
     * Feature: FR-AD-07 客戶因資源異動而取消
     * Rule: 預約狀態須為「待客戶確認」
     * Rule: 不受 24h 限制（因為是店家原因）；釋放 resource_locks
     * Effect: status 改為「已取消」
     */
    private void cancelByReassignment(HttpServletRequest req, HttpServletResponse resp, int apptId, String role, int userId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            conn.setAutoCommit(false);
            try {
                PreparedStatement ps = conn.prepareStatement("SELECT member_user_id, status FROM appointments WHERE id = ?");
                ps.setInt(1, apptId);
                ResultSet rs = ps.executeQuery();
                if (!rs.next()) { conn.rollback(); JsonUtil.notFound(resp); return; }
                int memberId = rs.getInt("member_user_id");
                String status = rs.getString("status");
                if ("Member".equals(role) && memberId != userId) {
                    conn.rollback(); JsonUtil.error(resp, 403, "只能操作自己的預約"); return;
                }
                if (!"待客戶確認".equals(status)) {
                    conn.rollback(); JsonUtil.error(resp, 400, "預約狀態不是「待客戶確認」"); return;
                }

                long now = System.currentTimeMillis();
                PreparedStatement upd = conn.prepareStatement(
                    "UPDATE appointments SET status = '已取消', pending_since = NULL, updated_at = ? WHERE id = ?");
                upd.setLong(1, now);
                upd.setInt(2, apptId);
                upd.executeUpdate();
                // 同步取消所有 service items
                PreparedStatement updItem = conn.prepareStatement(
                    "UPDATE appointment_service_items SET item_status = '已取消' WHERE appointment_id = ? AND item_status IN ('待服務', '進行中')");
                updItem.setInt(1, apptId);
                updItem.executeUpdate();
                // 釋放 resource locks
                PreparedStatement freeLocks = conn.prepareStatement(
                    "UPDATE resource_locks SET deleted_at = ? WHERE appointment_id = ? AND deleted_at IS NULL");
                freeLocks.setLong(1, now);
                freeLocks.setInt(2, apptId);
                freeLocks.executeUpdate();

                insertAuditLog(conn, userId, "客戶取消改派", "appointments", apptId, null, null);

                conn.commit();
                JsonUtil.ok(resp, Map.of("appointmentId", apptId, "status", "已取消"));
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
     * Helper for insertAuditLog (delegates to UserServlet.insertAuditLog static method)
     */
    private static void insertAuditLog(Connection conn, int userId, String action, String targetType, int targetId, String before, String after) throws SQLException {
        UserServlet.insertAuditLog(conn, userId, action, targetType, targetId, before, after);
    }

    private long getServiceStartTime(ResultSet rs) throws SQLException {
        Long serviceAt = (Long) rs.getObject("service_at");
        Long checkInAt = (Long) rs.getObject("check_in_at");
        if (serviceAt != null) return serviceAt;
        if (checkInAt != null) return checkInAt;
        return Long.MAX_VALUE;
    }

    private String apptToJson(ResultSet rs) throws SQLException {
        return "{\"status\":\"" + rs.getString("status") + "\",\"service_at\":" + rs.getObject("service_at") + "}";
    }

    private Long parseLong(Object obj) {
        if (obj == null) return null;
        // Strip groomer suffix added by frontend (e.g. "2026-05-17T09:00@4"), then parse
        String raw = obj.toString();
        int atIdx = raw.indexOf('@');
        String s = atIdx >= 0 ? raw.substring(0, atIdx) : raw;
        try { return Long.parseLong(s); } catch (NumberFormatException ignored) {}
        // Try ISO datetime: "2026-05-17T09:00" or "2026-05-17T09:00:00"
        try {
            java.time.LocalDateTime ldt = java.time.LocalDateTime.parse(s);
            return ldt.atZone(java.time.ZoneId.of("Asia/Taipei")).toInstant().toEpochMilli();
        } catch (Exception ignored) {}
        return null;
    }

    private Map<String, Object> apptRowToMap(ResultSet rs) throws SQLException {
        Map<String, Object> m = new HashMap<>();
        m.put("id", rs.getInt("id"));
        m.put("appointmentNo", rs.getString("appointment_no"));
        m.put("memberUserId", rs.getInt("member_user_id"));
        m.put("memberName", rs.getString("member_name"));
        try { m.put("memberPhone", rs.getString("member_phone")); } catch (SQLException ignored) {}
        m.put("petId", rs.getInt("pet_id"));
        m.put("petName", rs.getString("pet_name"));
        m.put("petType", rs.getString("pet_type"));
        m.put("bookingType", rs.getString("booking_type"));
        m.put("status", rs.getString("status"));
        m.put("paymentStatus", rs.getString("payment_status"));
        m.put("estimatedFee", rs.getObject("estimated_fee"));
        m.put("checkInAt", rs.getObject("check_in_at"));
        m.put("checkOutAt", rs.getObject("check_out_at"));
        m.put("serviceAt", rs.getObject("service_at"));
        m.put("notes", rs.getString("notes"));
        // FR-AD-07 待客戶確認相關欄位
        try { m.put("confirmRequiredReason", rs.getString("confirm_required_reason")); } catch (SQLException ignored) {}
        try { m.put("reassignmentSnapshot", rs.getString("reassignment_snapshot")); } catch (SQLException ignored) {}
        try { m.put("triggeredByClosureId", rs.getObject("triggered_by_closure_id")); } catch (SQLException ignored) {}
        try { m.put("pendingSince", rs.getObject("pending_since")); } catch (SQLException ignored) {}
        m.put("createdAt", rs.getLong("created_at"));
        try { m.put("hasSpecialNeeds", rs.getBoolean("has_special_needs")); } catch (SQLException ignored) {}
        return m;
    }
}
