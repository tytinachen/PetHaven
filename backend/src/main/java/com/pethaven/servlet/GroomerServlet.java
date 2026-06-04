package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.sql.*;
import java.util.*;

/**
 * Feature: 管理美容師排程, 查看個人排程
 * spec/features/管理美容師排程.feature
 * spec/features/查看個人排程.feature
 *
 * Rule: 管理員可更新美容師可承接的服務項目
 * Rule: 管理員可更新美容師可用時段
 * Rule: 非管理員不可管理美容師排程
 * Rule: 美容師可查看個人工作排程（時段視角）
 * Rule: 非美容師不可查看美容師個人排程
 */
public class GroomerServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        String path = req.getPathInfo();

        if (path != null && path.equals("/schedule")) {
            // Rule: 美容師可查看個人工作排程
            if (!"Groomer".equals(role)) {
                JsonUtil.error(resp, 403, "僅美容師可查看個人排程"); return;
            }
            getMySchedule(resp, userId);
        } else if (path != null && path.equals("/me/pets")) {
            // 美容師：列出自己服務過（或當前待服務）的寵物
            if (!"Groomer".equals(role)) {
                JsonUtil.error(resp, 403, "僅美容師可查看自己服務過的寵物"); return;
            }
            listGroomerPets(resp, userId);
        } else if (path != null && path.matches("/me/pets/\\d+")) {
            // 該寵物對「我」這位美容師的彙整：歷史服務紀錄、提交過的異常回報
            if (!"Groomer".equals(role)) {
                JsonUtil.error(resp, 403, "僅美容師可查看自己服務過的寵物"); return;
            }
            int petId = Integer.parseInt(path.split("/")[3]);
            getGroomerPetDetail(resp, userId, petId);
        } else if (path != null && path.matches("/\\d+/schedule")) {
            // Admin viewing a groomer's schedule
            if (!"Administrator".equals(role)) {
                JsonUtil.error(resp, 403, "無權限"); return;
            }
            int groomerId = Integer.parseInt(path.split("/")[1]);
            getMySchedule(resp, groomerId);
        } else if (path != null && path.matches("/\\d+/services")) {
            int groomerId = Integer.parseInt(path.split("/")[1]);
            getGroomerServices(resp, groomerId);
        } else {
            // List all groomers (for admin/front desk)
            listGroomers(resp, role);
        }
    }

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");

        // Rule: 非管理員不可管理美容師排程
        if (!"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅管理員可管理美容師排程"); return;
        }

        String path = req.getPathInfo();
        if (path != null && path.matches("/\\d+/services")) {
            int groomerId = Integer.parseInt(path.split("/")[1]);
            updateGroomerServices(req, resp, groomerId);
        } else if (path != null && path.matches("/\\d+/slots")) {
            int groomerId = Integer.parseInt(path.split("/")[1]);
            updateGroomerSlots(req, resp, groomerId);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    private void listGroomers(HttpServletResponse resp, String role) throws IOException {
        if (!List.of("Administrator", "Front Desk").contains(role)) {
            JsonUtil.error(resp, 403, "無權限"); return;
        }
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT id, name, account, phone, account_status FROM users WHERE role = 'Groomer' ORDER BY name");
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
     * Feature: 查看個人排程
     * Rule: 美容師可查看個人工作排程（時段視角）
     */
    private void getMySchedule(HttpServletResponse resp, int groomerId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            // Get recurring slots
            PreparedStatement slotsPs = conn.prepareStatement(
                "SELECT * FROM groomer_slots WHERE groomer_user_id = ? AND is_active = true ORDER BY weekday, slot_start");
            slotsPs.setInt(1, groomerId);
            ResultSet slotsRs = slotsPs.executeQuery();
            List<Map<String, Object>> slots = new ArrayList<>();
            while (slotsRs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("id", slotsRs.getInt("id"));
                m.put("weekday", slotsRs.getInt("weekday"));
                m.put("slotStart", slotsRs.getString("slot_start"));
                m.put("slotEnd", slotsRs.getString("slot_end"));
                m.put("isActive", slotsRs.getBoolean("is_active"));
                slots.add(m);
            }

            // Get upcoming appointments assigned to this groomer
            PreparedStatement apptPs = conn.prepareStatement(
                "SELECT a.id, a.appointment_no, a.status, a.service_at, a.check_in_at, a.booking_type, " +
                "p.name as pet_name, p.pet_type, p.id as pet_id, u.name as member_name, " +
                "s.name as service_name " +
                "FROM appointments a " +
                "JOIN appointment_service_items asi ON a.id = asi.appointment_id AND asi.assigned_groomer_id = ? " +
                "JOIN pets p ON a.pet_id = p.id " +
                "JOIN users u ON a.member_user_id = u.id " +
                "JOIN services s ON asi.service_id = s.id " +
                "WHERE a.status IN ('待服務', '服務完成_待交付') " +
                "ORDER BY COALESCE(a.service_at, a.check_in_at) ASC");
            apptPs.setInt(1, groomerId);
            ResultSet apptRs = apptPs.executeQuery();
            List<Map<String, Object>> appointments = new ArrayList<>();
            while (apptRs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("appointmentId", apptRs.getInt("id"));
                m.put("appointmentNo", apptRs.getString("appointment_no"));
                m.put("status", apptRs.getString("status"));
                m.put("serviceAt", apptRs.getObject("service_at"));
                m.put("checkInAt", apptRs.getObject("check_in_at"));
                m.put("bookingType", apptRs.getString("booking_type"));
                m.put("petName", apptRs.getString("pet_name"));
                m.put("petType", apptRs.getString("pet_type"));
                m.put("petId", apptRs.getInt("pet_id"));
                m.put("memberName", apptRs.getString("member_name"));
                m.put("serviceName", apptRs.getString("service_name"));
                appointments.add(m);
            }

            JsonUtil.ok(resp, Map.of("slots", slots, "appointments", appointments));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void getGroomerServices(HttpServletResponse resp, int groomerId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT gs.*, s.name as service_name, s.service_type, s.price FROM groomer_services gs " +
                "JOIN services s ON gs.service_id = s.id WHERE gs.groomer_user_id = ?");
            ps.setInt(1, groomerId);
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("serviceId", rs.getInt("service_id"));
                m.put("serviceName", rs.getString("service_name"));
                m.put("serviceType", rs.getString("service_type"));
                m.put("price", rs.getInt("price"));
                list.add(m);
            }
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 美容師查看自己服務過的寵物（含待服務）
     *
     * 寵物以「曾被分派給此美容師的 appointment_service_items.assigned_groomer_id = groomerId」為依據。
     * 同時附上飼主資訊（姓名、電話）、以及該美容師最近一次接觸的時間，方便排序。
     */
    private void listGroomerPets(HttpServletResponse resp, int groomerId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT p.id, p.name, p.pet_type, p.breed, p.age, p.photo_url, p.has_special_needs, " +
                "       p.owner_user_id, u.name AS owner_name, u.phone AS owner_phone, " +
                "       MAX(COALESCE(asi.start_at, a.service_at, a.check_in_at, a.created_at)) AS last_seen_at, " +
                "       COUNT(DISTINCT a.id) AS appointment_count " +
                "FROM appointment_service_items asi " +
                "JOIN appointments a ON a.id = asi.appointment_id " +
                "JOIN pets p ON p.id = a.pet_id " +
                "JOIN users u ON u.id = p.owner_user_id " +
                "WHERE asi.assigned_groomer_id = ? AND asi.item_status <> '已取消' " +
                "GROUP BY p.id, p.name, p.pet_type, p.breed, p.age, p.photo_url, p.has_special_needs, " +
                "         p.owner_user_id, u.name, u.phone " +
                "ORDER BY last_seen_at DESC NULLS LAST"
            );
            ps.setInt(1, groomerId);
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("id",              rs.getInt("id"));
                m.put("name",            rs.getString("name"));
                m.put("petType",         rs.getString("pet_type"));
                m.put("breed",           rs.getString("breed"));
                m.put("age",             rs.getObject("age"));
                m.put("photoUrl",        rs.getString("photo_url"));
                m.put("hasSpecialNeeds", rs.getBoolean("has_special_needs"));
                m.put("ownerUserId",     rs.getInt("owner_user_id"));
                m.put("ownerName",       rs.getString("owner_name"));
                m.put("ownerPhone",      rs.getString("owner_phone"));
                m.put("lastSeenAt",      rs.getObject("last_seen_at"));
                m.put("appointmentCount",rs.getInt("appointment_count"));
                list.add(m);
            }
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * 該寵物對「此美容師」的彙整：寵物基本資料 + 服務過 / 待服務的 appointment list
     *   + 該美容師留下的 service_records + 該美容師提交的 incident_reports
     */
    private void getGroomerPetDetail(HttpServletResponse resp, int groomerId, int petId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            // 1) 寵物基本 + 飼主
            PreparedStatement petPs = conn.prepareStatement(
                "SELECT p.*, u.name AS owner_name, u.phone AS owner_phone " +
                "FROM pets p JOIN users u ON u.id = p.owner_user_id WHERE p.id = ?"
            );
            petPs.setInt(1, petId);
            ResultSet petRs = petPs.executeQuery();
            if (!petRs.next()) { JsonUtil.notFound(resp); return; }
            Map<String, Object> pet = new HashMap<>();
            pet.put("id",              petRs.getInt("id"));
            pet.put("name",            petRs.getString("name"));
            pet.put("petType",         petRs.getString("pet_type"));
            pet.put("breed",           petRs.getString("breed"));
            pet.put("age",             petRs.getObject("age"));
            pet.put("vaccineInfo",     petRs.getString("vaccine_info"));
            pet.put("photoUrl",        petRs.getString("photo_url"));
            pet.put("hasSpecialNeeds", petRs.getBoolean("has_special_needs"));
            pet.put("ownerUserId",     petRs.getInt("owner_user_id"));
            pet.put("ownerName",       petRs.getString("owner_name"));
            pet.put("ownerPhone",      petRs.getString("owner_phone"));

            // 1.5) 安全檢查：此寵物確實有被這位美容師服務過 / 待服務
            PreparedStatement gateCheck = conn.prepareStatement(
                "SELECT 1 FROM appointment_service_items asi " +
                "JOIN appointments a ON a.id = asi.appointment_id " +
                "WHERE asi.assigned_groomer_id = ? AND a.pet_id = ? LIMIT 1"
            );
            gateCheck.setInt(1, groomerId);
            gateCheck.setInt(2, petId);
            if (!gateCheck.executeQuery().next()) {
                JsonUtil.error(resp, 403, "此寵物不在你服務過的紀錄中"); return;
            }

            // 2) 該美容師為此寵物服務過 / 待服務的 appointments
            //   DISTINCT 因為一筆預約可能有多個美容項目都被指派給同一位美容師
            PreparedStatement apptPs = conn.prepareStatement(
                "SELECT a.id, a.appointment_no, a.booking_type, a.status, " +
                "       a.service_at, a.check_in_at, a.check_out_at, a.created_at " +
                "FROM appointments a " +
                "WHERE a.pet_id = ? " +
                "  AND EXISTS (SELECT 1 FROM appointment_service_items asi " +
                "              WHERE asi.appointment_id = a.id AND asi.assigned_groomer_id = ?) " +
                "ORDER BY COALESCE(a.service_at, a.check_in_at, a.created_at) DESC"
            );
            apptPs.setInt(1, petId);
            apptPs.setInt(2, groomerId);
            ResultSet apptRs = apptPs.executeQuery();
            List<Map<String, Object>> appointments = new ArrayList<>();
            while (apptRs.next()) {
                Map<String, Object> a = new HashMap<>();
                a.put("id",            apptRs.getInt("id"));
                a.put("appointmentNo", apptRs.getString("appointment_no"));
                a.put("bookingType",   apptRs.getString("booking_type"));
                a.put("status",        apptRs.getString("status"));
                a.put("serviceAt",     apptRs.getObject("service_at"));
                a.put("checkInAt",     apptRs.getObject("check_in_at"));
                a.put("checkOutAt",    apptRs.getObject("check_out_at"));
                appointments.add(a);
            }

            // 3) 該美容師為此寵物所留下的 service_records
            PreparedStatement srPs = conn.prepareStatement(
                "SELECT sr.id, sr.appointment_id, sr.record_type, sr.content_json, " +
                "       sr.before_photo_urls, sr.after_photo_urls, sr.completed_at, " +
                "       a.appointment_no " +
                "FROM service_records sr " +
                "JOIN appointments a ON a.id = sr.appointment_id " +
                "WHERE sr.groomer_user_id = ? AND a.pet_id = ? " +
                "ORDER BY sr.completed_at DESC NULLS LAST"
            );
            srPs.setInt(1, groomerId);
            srPs.setInt(2, petId);
            ResultSet srRs = srPs.executeQuery();
            List<Map<String, Object>> records = new ArrayList<>();
            while (srRs.next()) {
                Map<String, Object> r = new HashMap<>();
                r.put("id",              srRs.getInt("id"));
                r.put("appointmentId",   srRs.getInt("appointment_id"));
                r.put("appointmentNo",   srRs.getString("appointment_no"));
                r.put("recordType",      srRs.getString("record_type"));
                r.put("contentJson",     srRs.getString("content_json"));
                r.put("beforePhotoUrls", srRs.getString("before_photo_urls"));
                r.put("afterPhotoUrls",  srRs.getString("after_photo_urls"));
                r.put("completedAt",     srRs.getObject("completed_at"));
                records.add(r);
            }

            // 4) 該美容師為此寵物提交過的 incident_reports
            PreparedStatement incPs = conn.prepareStatement(
                "SELECT ir.id, ir.appointment_id, ir.severity, ir.content, " +
                "       ir.acknowledged_by_front_desk, ir.created_at, a.appointment_no " +
                "FROM incident_reports ir " +
                "JOIN appointments a ON a.id = ir.appointment_id " +
                "WHERE ir.groomer_user_id = ? AND a.pet_id = ? " +
                "ORDER BY ir.created_at DESC"
            );
            incPs.setInt(1, groomerId);
            incPs.setInt(2, petId);
            ResultSet incRs = incPs.executeQuery();
            List<Map<String, Object>> incidents = new ArrayList<>();
            while (incRs.next()) {
                Map<String, Object> i = new HashMap<>();
                i.put("id",                       incRs.getInt("id"));
                i.put("appointmentId",            incRs.getInt("appointment_id"));
                i.put("appointmentNo",            incRs.getString("appointment_no"));
                i.put("severity",                 incRs.getString("severity"));
                i.put("content",                  incRs.getString("content"));
                i.put("acknowledgedByFrontDesk",  incRs.getBoolean("acknowledged_by_front_desk"));
                i.put("createdAt",                incRs.getLong("created_at"));
                incidents.add(i);
            }

            Map<String, Object> out = new HashMap<>();
            out.put("pet", pet);
            out.put("appointments", appointments);
            out.put("serviceRecords", records);
            out.put("incidents", incidents);
            JsonUtil.ok(resp, out);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 管理美容師排程
     * Rule: 管理員可更新美容師可承接的服務項目
     */
    private void updateGroomerServices(HttpServletRequest req, HttpServletResponse resp, int groomerId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        Object serviceIdsObj = body.get("service_ids");

        if (!(serviceIdsObj instanceof List<?>)) {
            JsonUtil.badRequest(resp, "service_ids 必須為陣列"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // Verify groomer exists
            PreparedStatement checkPs = conn.prepareStatement("SELECT role FROM users WHERE id = ? AND role = 'Groomer'");
            checkPs.setInt(1, groomerId);
            if (!checkPs.executeQuery().next()) { JsonUtil.notFound(resp); return; }

            // Delete existing
            PreparedStatement del = conn.prepareStatement("DELETE FROM groomer_services WHERE groomer_user_id = ?");
            del.setInt(1, groomerId);
            del.executeUpdate();

            // Insert new
            for (Object svcId : (List<?>) serviceIdsObj) {
                PreparedStatement ins = conn.prepareStatement(
                    "INSERT INTO groomer_services (groomer_user_id, service_id) VALUES (?, ?) ON CONFLICT DO NOTHING");
                ins.setInt(1, groomerId);
                ins.setInt(2, Integer.parseInt(svcId.toString()));
                ins.executeUpdate();
            }

            JsonUtil.ok(resp, Map.of("groomerId", groomerId, "message", "服務項目更新成功"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 管理美容師排程
     * Rule: 管理員可更新美容師可用時段
     * Rule: 時段須落在營業時間 09:00–18:00 內，且 slot_start &lt; slot_end
     * Rule: weekday 範圍 1(週一)–7(週日)
     */
    private void updateGroomerSlots(HttpServletRequest req, HttpServletResponse resp, int groomerId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        Object slotsObj = body.get("slots");

        if (!(slotsObj instanceof List<?>)) {
            JsonUtil.badRequest(resp, "slots 必須為陣列"); return;
        }

        // 先驗證每個 slot 落在營業時間 09:00–18:00、weekday 1–7、start < end，
        // 並且同一個 weekday 只能有一筆（每天只設定一個工作區間，午休由可預約時段計算階段排除）
        final java.time.LocalTime BIZ_OPEN  = java.time.LocalTime.of(9, 0);
        final java.time.LocalTime BIZ_CLOSE = java.time.LocalTime.of(18, 0);
        java.util.Set<Integer> seenWeekdays = new java.util.HashSet<>();
        for (Object slotObj : (List<?>) slotsObj) {
            if (!(slotObj instanceof Map<?, ?> slot)) {
                JsonUtil.badRequest(resp, "slots 陣列元素須為物件"); return;
            }
            int wd;
            try { wd = Integer.parseInt(String.valueOf(slot.get("weekday"))); }
            catch (NumberFormatException e) { JsonUtil.badRequest(resp, "weekday 須為整數"); return; }
            if (wd < 1 || wd > 7) {
                JsonUtil.badRequest(resp, "weekday 須為 1（週一）至 7（週日）"); return;
            }
            if (!seenWeekdays.add(wd)) {
                JsonUtil.badRequest(resp, "同一天只能設定一個工作區間（weekday " + wd + " 重複）"); return;
            }
            String startStr = String.valueOf(slot.get("slot_start"));
            String endStr   = String.valueOf(slot.get("slot_end"));
            java.time.LocalTime start, end;
            try {
                start = java.time.LocalTime.parse(startStr);
                end   = java.time.LocalTime.parse(endStr);
            } catch (Exception e) {
                JsonUtil.badRequest(resp, "slot_start / slot_end 須為 HH:mm 格式"); return;
            }
            if (!start.isBefore(end)) {
                JsonUtil.badRequest(resp, "slot_start 須早於 slot_end"); return;
            }
            if (start.isBefore(BIZ_OPEN) || end.isAfter(BIZ_CLOSE)) {
                JsonUtil.badRequest(resp, "可用時段須落在營業時間 09:00–18:00 內"); return;
            }
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // Verify groomer exists
            PreparedStatement checkPs = conn.prepareStatement("SELECT role FROM users WHERE id = ? AND role = 'Groomer'");
            checkPs.setInt(1, groomerId);
            if (!checkPs.executeQuery().next()) { JsonUtil.notFound(resp); return; }

            // Delete existing slots
            PreparedStatement del = conn.prepareStatement(
                "DELETE FROM groomer_slots WHERE groomer_user_id = ?");
            del.setInt(1, groomerId);
            del.executeUpdate();

            // Insert new slots
            for (Object slotObj : (List<?>) slotsObj) {
                Map<?, ?> slot = (Map<?, ?>) slotObj;
                PreparedStatement ins = conn.prepareStatement(
                    "INSERT INTO groomer_slots (groomer_user_id, weekday, slot_start, slot_end, is_active) VALUES (?, ?, ?, ?, true)");
                ins.setInt(1, groomerId);
                ins.setInt(2, Integer.parseInt(slot.get("weekday").toString()));
                ins.setString(3, (String) slot.get("slot_start"));
                ins.setString(4, (String) slot.get("slot_end"));
                ins.executeUpdate();
            }

            JsonUtil.ok(resp, Map.of("groomerId", groomerId, "message", "可用時段更新成功"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }
}
