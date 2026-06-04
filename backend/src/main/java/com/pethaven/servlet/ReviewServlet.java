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
 * Feature: 提交評價
 * spec/features/提交評價.feature
 *
 * Rule: 只有狀態為「已完成」且尚無評價記錄的預約才可提交評價
 * Rule: 訪客不可提交評價
 * Rule: 會員只可評價自己的預約
 */
@MultipartConfig(maxFileSize = 5 * 1024 * 1024, maxRequestSize = 12 * 1024 * 1024)
public class ReviewServlet extends HttpServlet {

    private static final String UPLOAD_DIR = "uploads/reviews";

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");

        // Rule: 訪客不可提交評價 (handled by AuthFilter)
        // Rule: 只有會員可提交評價
        if (!"Member".equals(role)) {
            JsonUtil.error(resp, 403, "僅會員可提交評價"); return;
        }

        // POST /reviews/{id}/photos -> 上傳評價照片
        String path = req.getPathInfo();
        if (path != null && path.matches("/\\d+/photos")) {
            int reviewId = Integer.parseInt(path.split("/")[1]);
            uploadPhotos(req, resp, reviewId, userId);
            return;
        }

        Map<String, Object> body = JsonUtil.readBody(req);
        Object apptIdObj = body.get("appointment_id");
        Object ratingObj = body.get("rating");

        if (apptIdObj == null || ratingObj == null) {
            JsonUtil.badRequest(resp, "appointment_id 與 rating 為必填"); return;
        }

        int apptId = Integer.parseInt(apptIdObj.toString());
        int rating;
        try {
            rating = Integer.parseInt(ratingObj.toString());
        } catch (NumberFormatException e) {
            JsonUtil.badRequest(resp, "rating 須為整數"); return;
        }

        if (rating < 1 || rating > 5) {
            JsonUtil.badRequest(resp, "rating 須介於 1 到 5 之間"); return;
        }

        String content = (String) body.get("comment");
        String photoUrls = (String) body.get("photo_urls");

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement apptPs = conn.prepareStatement(
                "SELECT status, member_user_id FROM appointments WHERE id = ?");
            apptPs.setInt(1, apptId);
            ResultSet apptRs = apptPs.executeQuery();
            if (!apptRs.next()) { JsonUtil.notFound(resp); return; }

            // Rule: 會員只可評價自己的預約
            if (apptRs.getInt("member_user_id") != userId) {
                JsonUtil.error(resp, 403, "只能評價自己的預約"); return;
            }

            // Rule: 只有狀態為「已完成」的預約才可提交評價
            if (!"已完成".equals(apptRs.getString("status"))) {
                JsonUtil.badRequest(resp, "只有狀態為「已完成」的預約才可提交評價"); return;
            }

            // Rule: 尚無評價記錄的預約才可提交
            PreparedStatement reviewCheck = conn.prepareStatement(
                "SELECT id FROM reviews WHERE appointment_id = ?");
            reviewCheck.setInt(1, apptId);
            if (reviewCheck.executeQuery().next()) {
                JsonUtil.badRequest(resp, "此預約已有評價記錄"); return;
            }

            long now = System.currentTimeMillis();
            PreparedStatement ps = conn.prepareStatement(
                "INSERT INTO reviews (appointment_id, member_user_id, rating, content, photo_urls, created_at) VALUES (?, ?, ?, ?, ?, ?)",
                Statement.RETURN_GENERATED_KEYS);
            ps.setInt(1, apptId);
            ps.setInt(2, userId);
            ps.setInt(3, rating);
            ps.setString(4, content);
            ps.setString(5, photoUrls);
            ps.setLong(6, now);
            ps.executeUpdate();

            ResultSet keys = ps.getGeneratedKeys();
            keys.next();
            JsonUtil.created(resp, Map.of(
                "reviewId", keys.getInt(1),
                "appointmentId", apptId,
                "rating", rating
            ));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String apptParam = req.getParameter("appointment_id");
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps;
            if (apptParam != null) {
                ps = conn.prepareStatement(
                    "SELECT r.*, u.name as member_name FROM reviews r " +
                    "JOIN users u ON r.member_user_id = u.id WHERE r.appointment_id = ?");
                ps.setInt(1, Integer.parseInt(apptParam));
                ResultSet rs = ps.executeQuery();
                if (!rs.next()) { JsonUtil.ok(resp, null); return; }
                Map<String, Object> m = reviewRowToMap(rs);
                JsonUtil.ok(resp, m);
            } else {
                ps = conn.prepareStatement(
                    "SELECT r.*, u.name as member_name FROM reviews r " +
                    "JOIN users u ON r.member_user_id = u.id ORDER BY r.created_at DESC LIMIT 50");
                ResultSet rs = ps.executeQuery();
                List<Map<String, Object>> list = new ArrayList<>();
                while (rs.next()) list.add(reviewRowToMap(rs));
                JsonUtil.ok(resp, list);
            }
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * POST /reviews/{id}/photos
     * Upload review photos. Field name: "photo".
     * Filename format: {account}-review-{reviewId}-{seq:05d}.{ext}
     */
    private void uploadPhotos(HttpServletRequest req, HttpServletResponse resp,
                              int reviewId, int memberId) throws IOException {
        String account;
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT u.account FROM reviews r JOIN users u ON r.member_user_id = u.id WHERE r.id = ? AND r.member_user_id = ?");
            ps.setInt(1, reviewId); ps.setInt(2, memberId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.error(resp, 403, "無此評價或無權限"); return; }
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

        String prefix = account + "-review-" + reviewId + "-";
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
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement sel = conn.prepareStatement("SELECT photo_urls FROM reviews WHERE id = ?");
            sel.setInt(1, reviewId);
            ResultSet rs = sel.executeQuery();
            String existing = rs.next() ? rs.getString(1) : null;
            String updated = (existing == null || existing.isBlank()) ? photoUrl : existing + "," + photoUrl;
            PreparedStatement upd = conn.prepareStatement("UPDATE reviews SET photo_urls = ? WHERE id = ?");
            upd.setString(1, updated); upd.setInt(2, reviewId);
            upd.executeUpdate();
        } catch (SQLException e) { JsonUtil.error(resp, 500, e.getMessage()); return; }

        JsonUtil.ok(resp, Map.of("photoUrl", photoUrl, "reviewId", reviewId));
    }

    private Map<String, Object> reviewRowToMap(ResultSet rs) throws SQLException {
        Map<String, Object> m = new HashMap<>();
        m.put("id", rs.getInt("id"));
        m.put("appointmentId", rs.getInt("appointment_id"));
        m.put("memberUserId", rs.getInt("member_user_id"));
        m.put("memberName", rs.getString("member_name"));
        m.put("rating", rs.getInt("rating"));
        m.put("content", rs.getString("content"));
        m.put("photoUrls", rs.getString("photo_urls"));
        m.put("createdAt", rs.getLong("created_at"));
        return m;
    }
}
