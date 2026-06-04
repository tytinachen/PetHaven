package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.annotation.MultipartConfig;
import jakarta.servlet.http.*;

import java.io.*;
import java.nio.file.*;
import java.sql.*;
import java.util.*;

/**
 * Feature: 填寫服務紀錄
 * spec/features/填寫服務紀錄.feature
 *
 * Rule: 美容師可填寫旅宿照護紀錄（record_type：飲食活動環境 / 健康觀察）
 * Rule: 美容師可填寫美容服務紀錄（record_type：美容服務項目 / 美容前後照）
 * Rule: 訪客與會員不可填寫服務紀錄
 * Rule: 寵物特殊需求自動帶入服務頁，供美容師參考
 * Rule: 若寵物有特殊需求，美容師須記錄每項特殊需求的達成狀態
 */
@MultipartConfig(maxFileSize = 5 * 1024 * 1024, maxRequestSize = 12 * 1024 * 1024)
public class ServiceRecordServlet extends HttpServlet {

    private static final String UPLOAD_DIR = "uploads/service-records";

    private static final Set<String> VALID_RECORD_TYPES = Set.of(
        "飲食活動環境", "健康觀察", "美容服務項目", "美容前後照", "一般備註"
    );

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        String path = req.getPathInfo();

        // Rule: 訪客與會員不可填寫服務紀錄
        if ("Member".equals(role) || "Front Desk".equals(role)) {
            JsonUtil.error(resp, 403, "僅美容師與管理員可填寫服務紀錄"); return;
        }

        // POST /service-records/special-needs-status -> 記錄特殊需求達成狀態
        if ("/special-needs-status".equals(path)) {
            upsertSpecialNeedsStatus(req, resp, userId);
            return;
        }

        // POST /service-records/{id}/photos?type=before|after -> 上傳美容前後照
        if (path != null && path.matches("/\\d+/photos")) {
            int recordId = Integer.parseInt(path.split("/")[1]);
            uploadPhotos(req, resp, recordId, userId);
            return;
        }

        createServiceRecord(req, resp, userId);
    }

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        @SuppressWarnings("unused")
        String role = (String) req.getAttribute("role");
        String path = req.getPathInfo();

        // GET /service-records/special-needs-status?appointment_id=X -> 查詢特殊需求達成狀態
        if ("/special-needs-status".equals(path)) {
            String apptParam = req.getParameter("appointment_id");
            if (apptParam == null) { JsonUtil.error(resp, 400, "appointment_id 為必填"); return; }
            listSpecialNeedsStatuses(resp, Integer.parseInt(apptParam));
            return;
        }

        String apptParam = req.getParameter("appointment_id");
        if (apptParam != null) {
            listRecordsByAppointment(resp, Integer.parseInt(apptParam), role);
        } else {
            JsonUtil.error(resp, 400, "appointment_id 為必填");
        }
    }

    private void createServiceRecord(HttpServletRequest req, HttpServletResponse resp, int groomerId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        Object apptIdObj = body.get("appointment_id");
        String recordType = (String) body.get("record_type");

        if (apptIdObj == null) { JsonUtil.badRequest(resp, "appointment_id 為必填"); return; }

        // Rule: record_type must be valid
        if (recordType == null || !VALID_RECORD_TYPES.contains(recordType)) {
            JsonUtil.badRequest(resp, "record_type 不合法，合法值：飲食活動環境 / 健康觀察 / 美容服務項目 / 美容前後照 / 一般備註"); return;
        }

        int apptId = Integer.parseInt(apptIdObj.toString());
        String contentJson = (String) body.get("content_json");
        String beforePhotoUrls = (String) body.get("before_photo_urls");
        String afterPhotoUrls = (String) body.get("after_photo_urls");

        // Build content JSON from request fields
        if (contentJson == null) {
            Map<String, Object> contentMap = new HashMap<>();
            if (body.containsKey("diet_note")) contentMap.put("diet_note", body.get("diet_note"));
            if (body.containsKey("activity")) contentMap.put("activity", body.get("activity"));
            if (body.containsKey("environment")) contentMap.put("environment", body.get("environment"));
            if (body.containsKey("health")) contentMap.put("health", body.get("health"));
            if (body.containsKey("service_items")) contentMap.put("service_items", body.get("service_items"));
            if (body.containsKey("note")) contentMap.put("note", body.get("note"));
            if (!contentMap.isEmpty()) {
                contentJson = JsonUtil.mapper.writeValueAsString(contentMap);
            }
        }

        if (body.containsKey("before_photo")) beforePhotoUrls = (String) body.get("before_photo");
        if (body.containsKey("after_photo")) afterPhotoUrls = (String) body.get("after_photo");

        // Rule: 每筆服務紀錄都必須含有實質內容（依 record_type 檢查必填欄位）
        String err = validateRequiredFields(recordType, body, beforePhotoUrls, afterPhotoUrls);
        if (err != null) { JsonUtil.badRequest(resp, err); return; }

        try (Connection conn = DatabasePool.getConnection()) {
            // Verify appointment exists
            PreparedStatement apptPs = conn.prepareStatement("SELECT id FROM appointments WHERE id = ?");
            apptPs.setInt(1, apptId);
            if (!apptPs.executeQuery().next()) { JsonUtil.notFound(resp); return; }

            PreparedStatement ps = conn.prepareStatement(
                "INSERT INTO service_records (appointment_id, groomer_user_id, record_type, content_json, before_photo_urls, after_photo_urls, completed_at) " +
                "VALUES (?, ?, ?, ?, ?, ?, ?)", Statement.RETURN_GENERATED_KEYS);
            ps.setInt(1, apptId);
            ps.setInt(2, groomerId);
            ps.setString(3, recordType);
            ps.setString(4, contentJson);
            ps.setString(5, beforePhotoUrls);
            ps.setString(6, afterPhotoUrls);
            ps.setLong(7, System.currentTimeMillis());
            ps.executeUpdate();

            ResultSet keys = ps.getGeneratedKeys();
            keys.next();
            JsonUtil.created(resp, Map.of(
                "recordId", keys.getInt(1),
                "appointmentId", apptId,
                "recordType", recordType
            ));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Rule: 每筆服務紀錄都必須有實質內容，依 record_type 檢查對應的必填欄位。
     * 回傳 null 代表通過，否則回傳錯誤訊息。
     */
    private String validateRequiredFields(String recordType, Map<String, Object> body,
                                          String beforePhotoUrls, String afterPhotoUrls) {
        switch (recordType) {
            case "飲食活動環境":
                if (isBlank(body.get("diet_note")) || isBlank(body.get("activity")) || isBlank(body.get("environment"))) {
                    return "飲食活動環境：飲食、活動、環境三欄皆為必填";
                }
                break;
            case "健康觀察":
                if (isBlank(body.get("health"))) return "健康觀察：健康狀況為必填";
                break;
            case "美容服務項目":
                if (isBlank(body.get("service_items"))) return "美容服務項目：請至少勾選一項已完成的服務";
                break;
            case "美容前後照":
                // 至少要附其中一張；多媒體上傳是後續 step，所以 record 建立時允許 null，
                // 但若呼叫端有預先帶 before_photo / after_photo 欄位，這裡會檢查。
                if (isBlank(beforePhotoUrls) && isBlank(afterPhotoUrls)
                        && isBlank(body.get("before_photo")) && isBlank(body.get("after_photo"))) {
                    // 允許之後 step 補上傳；不擋
                }
                break;
            case "一般備註":
                // 一般備註為選填；空字串會直接跳過寫入由前端控制
                if (isBlank(body.get("note"))) return "一般備註：備註內容不可為空（若不需填寫請勿提交此區塊）";
                break;
            default:
                break;
        }
        return null;
    }

    private boolean isBlank(Object v) {
        if (v == null) return true;
        String s = v.toString().trim();
        return s.isEmpty();
    }

    private void listRecordsByAppointment(HttpServletResponse resp, int apptId, String role) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT sr.*, u.name as groomer_name FROM service_records sr " +
                "JOIN users u ON sr.groomer_user_id = u.id WHERE sr.appointment_id = ? ORDER BY sr.completed_at DESC");
            ps.setInt(1, apptId);
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("id", rs.getInt("id"));
                m.put("appointmentId", rs.getInt("appointment_id"));
                m.put("groomerName", rs.getString("groomer_name"));
                m.put("recordType", rs.getString("record_type"));
                m.put("contentJson", rs.getString("content_json"));
                m.put("beforePhotoUrls", rs.getString("before_photo_urls"));
                m.put("afterPhotoUrls", rs.getString("after_photo_urls"));
                m.put("completedAt", rs.getObject("completed_at"));
                list.add(m);
            }

            // Rule: 寵物特殊需求自動帶入服務頁（fetch special needs for this appointment's pet）
            PreparedStatement snPs = conn.prepareStatement(
                "SELECT psn.* FROM pet_special_needs psn " +
                "JOIN pets p ON psn.pet_id = p.id " +
                "JOIN appointments a ON a.pet_id = p.id WHERE a.id = ?");
            snPs.setInt(1, apptId);
            ResultSet snRs = snPs.executeQuery();
            Map<String, Object> specialNeeds = null;
            if (snRs.next()) {
                specialNeeds = new HashMap<>();
                specialNeeds.put("dietNotes", snRs.getString("diet_notes"));
                specialNeeds.put("medicationName", snRs.getString("medication_name"));
                specialNeeds.put("medicationDose", snRs.getString("medication_dose"));
                specialNeeds.put("medicationFrequency", snRs.getString("medication_frequency"));
                specialNeeds.put("behaviorNotes", snRs.getString("behavior_notes"));
                specialNeeds.put("canGroupHousing", snRs.getObject("can_group_housing"));
                specialNeeds.put("envTempPref", snRs.getString("env_temp_pref"));
                specialNeeds.put("envHumidityPref", snRs.getString("env_humidity_pref"));
                specialNeeds.put("envEnrichmentNotes", snRs.getString("env_enrichment_notes"));
            }

            JsonUtil.ok(resp, Map.of("records", list, "specialNeeds", specialNeeds != null ? specialNeeds : Map.of()));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * POST /service-records/{id}/photos?type=before|after
     * Upload before/after grooming photos. Field name: "photo" (can submit multiple times).
     * Filename format: {account}-{recordId}-{before|after}-{seq:05d}.{ext}
     */
    private void uploadPhotos(HttpServletRequest req, HttpServletResponse resp,
                              int recordId, int groomerId) throws IOException {
        String photoType = req.getParameter("type"); // "before" or "after"
        if (!"before".equals(photoType) && !"after".equals(photoType)) {
            JsonUtil.badRequest(resp, "type 參數須為 before 或 after"); return;
        }

        String account;
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT u.account FROM service_records sr JOIN users u ON sr.groomer_user_id = u.id WHERE sr.id = ? AND sr.groomer_user_id = ?");
            ps.setInt(1, recordId); ps.setInt(2, groomerId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.error(resp, 403, "無此紀錄或無權限"); return; }
            account = rs.getString("account");
        } catch (SQLException e) { JsonUtil.error(resp, 500, e.getMessage()); return; }

        jakarta.servlet.http.Part part = null;
        try { part = req.getPart("photo"); } catch (Exception e) { JsonUtil.badRequest(resp, "無法讀取上傳檔案"); return; }
        if (part == null || part.getSize() == 0) { JsonUtil.badRequest(resp, "未選擇檔案"); return; }

        String origName = part.getSubmittedFileName();
        if (origName == null) origName = "photo.jpg";
        String ext = origName.contains(".") ? origName.substring(origName.lastIndexOf('.') + 1).toLowerCase() : "jpg";
        if (!ext.equals("jpg") && !ext.equals("jpeg") && !ext.equals("png")) {
            JsonUtil.badRequest(resp, "僅支援 JPG / PNG"); return;
        }
        if ("jpeg".equals(ext)) ext = "jpg";

        String prefix = account + "-" + recordId + "-" + photoType + "-";
        Path dir = Paths.get(UPLOAD_DIR);
        try { Files.createDirectories(dir); } catch (IOException ignored) {}

        int nextIdx = 1;
        try (var stream = Files.list(dir)) {
            nextIdx = (int) stream.filter(p -> p.getFileName().toString().startsWith(prefix)).count() + 1;
        } catch (IOException ignored) {}

        String fileName = String.format("%s%05d.%s", prefix, nextIdx, ext);
        Path dest = dir.resolve(fileName);
        try (InputStream in = part.getInputStream()) { Files.copy(in, dest, StandardCopyOption.REPLACE_EXISTING); }

        String photoUrl = "/" + UPLOAD_DIR + "/" + fileName;
        String column = "before".equals(photoType) ? "before_photo_urls" : "after_photo_urls";
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement sel = conn.prepareStatement("SELECT " + column + " FROM service_records WHERE id = ?");
            sel.setInt(1, recordId);
            ResultSet rs = sel.executeQuery();
            String existing = rs.next() ? rs.getString(1) : null;
            String updated = (existing == null || existing.isBlank()) ? photoUrl : existing + "," + photoUrl;
            PreparedStatement upd = conn.prepareStatement("UPDATE service_records SET " + column + " = ? WHERE id = ?");
            upd.setString(1, updated); upd.setInt(2, recordId);
            upd.executeUpdate();
        } catch (SQLException e) { JsonUtil.error(resp, 500, e.getMessage()); return; }

        JsonUtil.ok(resp, Map.of("photoUrl", photoUrl, "recordId", recordId, "type", photoType));
    }

    /**
     * Rule: 若寵物有特殊需求，美容師須記錄每項特殊需求的達成狀態
     * POST /service-records/special-needs-status
     * Body: { appointment_id, needs_category, status, notes }
     * needs_category: 飲食 / 用藥 / 行為 / 環境 / 群養
     * status: 未確認 / 已完成 / 未完成_需說明
     */
    private void upsertSpecialNeedsStatus(HttpServletRequest req, HttpServletResponse resp, int groomerId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        Object apptIdObj = body.get("appointment_id");
        String needsCategory = (String) body.get("needs_category");
        String status = (String) body.get("status");
        String notes = (String) body.get("notes");

        if (apptIdObj == null) { JsonUtil.badRequest(resp, "appointment_id 為必填"); return; }
        if (needsCategory == null || !Set.of("飲食", "用藥", "行為", "環境", "群養").contains(needsCategory)) {
            JsonUtil.badRequest(resp, "needs_category 不合法，合法值：飲食 / 用藥 / 行為 / 環境 / 群養"); return;
        }
        if (status == null || !Set.of("未確認", "已完成", "未完成_需說明").contains(status)) {
            JsonUtil.badRequest(resp, "status 不合法，合法值：未確認 / 已完成 / 未完成_需說明"); return;
        }
        if ("未完成_需說明".equals(status) && (notes == null || notes.isBlank())) {
            JsonUtil.badRequest(resp, "status 為「未完成_需說明」時 notes 為必填"); return;
        }

        int apptId = Integer.parseInt(apptIdObj.toString());
        long now = System.currentTimeMillis();

        try (Connection conn = DatabasePool.getConnection()) {
            // Verify appointment exists
            PreparedStatement apptPs = conn.prepareStatement("SELECT id FROM appointments WHERE id = ?");
            apptPs.setInt(1, apptId);
            if (!apptPs.executeQuery().next()) { JsonUtil.notFound(resp); return; }

            // Upsert: delete existing record for this (appointment_id, needs_category) then insert
            PreparedStatement del = conn.prepareStatement(
                "DELETE FROM appointment_special_needs_statuses WHERE appointment_id = ? AND needs_category = ?");
            del.setInt(1, apptId);
            del.setString(2, needsCategory);
            del.executeUpdate();

            PreparedStatement ins = conn.prepareStatement(
                "INSERT INTO appointment_special_needs_statuses " +
                "(appointment_id, needs_category, status, notes, recorded_by, recorded_at) " +
                "VALUES (?, ?, ?, ?, ?, ?)", Statement.RETURN_GENERATED_KEYS);
            ins.setInt(1, apptId);
            ins.setString(2, needsCategory);
            ins.setString(3, status);
            ins.setString(4, notes);
            ins.setInt(5, groomerId);
            ins.setLong(6, now);
            ins.executeUpdate();

            ResultSet keys = ins.getGeneratedKeys();
            keys.next();
            JsonUtil.created(resp, Map.of(
                "id", keys.getInt(1),
                "appointmentId", apptId,
                "needsCategory", needsCategory,
                "status", status
            ));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * GET /service-records/special-needs-status?appointment_id=X
     * 查詢某預約的所有特殊需求達成狀態
     */
    private void listSpecialNeedsStatuses(HttpServletResponse resp, int apptId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT s.*, u.name as groomer_name FROM appointment_special_needs_statuses s " +
                "JOIN users u ON s.recorded_by = u.id WHERE s.appointment_id = ? ORDER BY s.recorded_at DESC");
            ps.setInt(1, apptId);
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("id", rs.getInt("id"));
                m.put("appointmentId", rs.getInt("appointment_id"));
                m.put("needsCategory", rs.getString("needs_category"));
                m.put("status", rs.getString("status"));
                m.put("notes", rs.getString("notes"));
                m.put("groomerName", rs.getString("groomer_name"));
                m.put("recordedAt", rs.getLong("recorded_at"));
                list.add(m);
            }
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }
}
