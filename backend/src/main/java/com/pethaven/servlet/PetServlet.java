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
 * Feature: 寵物資料管理
 * spec/features/寵物資料管理.feature
 *
 * Rule: 訪客不可存取寵物資料
 * Rule: 會員只可管理自有寵物資料
 * Rule: 寵物類型為必填欄位
 * Rule: 年齡若有填寫，須為正整數
 * Rule: 照片格式須為 JPG 或 PNG
 * Rule: 寵物特殊需求可記錄並帶入預約備註
 * Rule: 小動物額外可記錄溫濕度偏好與環境需求
 * Rule: 櫃檯可代替會員建立或修改寵物資料
 * Rule: 美容師可讀取服務所需寵物資料，但不可修改
 */
@MultipartConfig(maxFileSize = 5 * 1024 * 1024, maxRequestSize = 6 * 1024 * 1024)
public class PetServlet extends HttpServlet {

    private static final Set<String> VALID_PET_TYPES = Set.of("貓", "狗", "倉鼠", "天竺鼠", "兔子");
    private static final String UPLOAD_DIR = "uploads/pets";

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        String path = req.getPathInfo();

        if (path == null || path.equals("/")) {
            // List pets
            listPets(req, resp, role, userId);
        } else if (path.matches("/\\d+")) {
            int petId = Integer.parseInt(path.substring(1));
            getPet(resp, petId, role, userId);
        } else if (path.matches("/\\d+/special-needs")) {
            int petId = Integer.parseInt(path.split("/")[1]);
            getSpecialNeeds(resp, petId);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        String path = req.getPathInfo();

        if (path == null || path.equals("/")) {
            createPet(req, resp, role, userId);
        } else if (path.matches("/\\d+/special-needs")) {
            int petId = Integer.parseInt(path.split("/")[1]);
            upsertSpecialNeeds(req, resp, petId, role, userId);
        } else if (path.matches("/\\d+/photo")) {
            int petId = Integer.parseInt(path.split("/")[1]);
            uploadPhoto(req, resp, petId, role, userId);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");
        String path = req.getPathInfo();

        if (path != null && path.matches("/\\d+")) {
            int petId = Integer.parseInt(path.substring(1));
            updatePet(req, resp, petId, role, userId);
        } else if (path != null && path.matches("/\\d+/special-needs")) {
            int petId = Integer.parseInt(path.split("/")[1]);
            upsertSpecialNeeds(req, resp, petId, role, userId);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    private void listPets(HttpServletRequest req, HttpServletResponse resp, String role, int userId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps;
            if ("Member".equals(role)) {
                // Rule: 會員只可管理自有寵物資料
                ps = conn.prepareStatement(
                    "SELECT p.*, u.name as owner_name FROM pets p JOIN users u ON p.owner_user_id = u.id " +
                    "WHERE p.owner_user_id = ? ORDER BY p.created_at DESC");
                ps.setInt(1, userId);
            } else if (List.of("Front Desk", "Administrator", "Groomer").contains(role)) {
                String ownerParam = req.getParameter("owner_id");
                if (ownerParam != null) {
                    ps = conn.prepareStatement(
                        "SELECT p.*, u.name as owner_name FROM pets p JOIN users u ON p.owner_user_id = u.id " +
                        "WHERE p.owner_user_id = ? ORDER BY p.created_at DESC");
                    ps.setInt(1, Integer.parseInt(ownerParam));
                } else {
                    ps = conn.prepareStatement(
                        "SELECT p.*, u.name as owner_name FROM pets p JOIN users u ON p.owner_user_id = u.id " +
                        "ORDER BY p.created_at DESC");
                }
            } else {
                JsonUtil.error(resp, 403, "無權限"); return;
            }

            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) list.add(petRowToMap(rs));
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void getPet(HttpServletResponse resp, int petId, String role, int userId) throws IOException {
        // Rule: 美容師可讀取服務所需寵物資料
        if (!List.of("Member", "Front Desk", "Administrator", "Groomer").contains(role)) {
            JsonUtil.error(resp, 403, "無權限"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT p.*, u.name as owner_name FROM pets p JOIN users u ON p.owner_user_id = u.id WHERE p.id = ?");
            ps.setInt(1, petId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            // Rule: 會員只可管理自有寵物資料 (read)
            if ("Member".equals(role) && rs.getInt("owner_user_id") != userId) {
                JsonUtil.error(resp, 403, "無法查看他人寵物資料"); return;
            }

            JsonUtil.ok(resp, petRowToMap(rs));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void createPet(HttpServletRequest req, HttpServletResponse resp, String role, int userId) throws IOException {
        // Rule: 美容師不可修改 / 只有 Member、Front Desk、Administrator 可建立
        if ("Groomer".equals(role)) {
            JsonUtil.error(resp, 403, "美容師不可建立寵物資料"); return;
        }

        Map<String, Object> body = JsonUtil.readBody(req);
        String name = (String) body.get("name");
        String petType = (String) body.get("pet_type");
        String breed = (String) body.get("breed");
        Object ageObj = body.get("age");
        String vaccineInfo = (String) body.get("vaccine_info");
        String photoUrl = (String) body.get("photo_url");

        // Rule: 寵物類型為必填欄位
        if (petType == null || petType.isBlank()) {
            JsonUtil.badRequest(resp, "寵物類型為必填欄位"); return;
        }
        if (!VALID_PET_TYPES.contains(petType)) {
            JsonUtil.badRequest(resp, "寵物類型不合法"); return;
        }
        if (name == null || name.isBlank()) {
            JsonUtil.badRequest(resp, "寵物名稱為必填欄位"); return;
        }

        // Rule: 年齡若有填寫，須為正整數
        Integer age = null;
        if (ageObj != null) {
            try {
                age = Integer.parseInt(ageObj.toString());
                if (age <= 0) {
                    JsonUtil.badRequest(resp, "年齡須為正整數"); return;
                }
            } catch (NumberFormatException e) {
                JsonUtil.badRequest(resp, "年齡須為正整數"); return;
            }
        }

        // Determine owner
        int ownerUserId = userId;
        if ("Front Desk".equals(role) || "Administrator".equals(role)) {
            // Rule: 櫃檯可代替會員建立
            Object ownerParam = body.get("owner_user_id");
            if (ownerParam != null) {
                ownerUserId = Integer.parseInt(ownerParam.toString());
            }
        }

        try (Connection conn = DatabasePool.getConnection()) {
            long now = System.currentTimeMillis();
            PreparedStatement ps = conn.prepareStatement(
                "INSERT INTO pets (owner_user_id, name, pet_type, breed, age, vaccine_info, photo_url, has_special_needs, created_at, updated_at) " +
                "VALUES (?, ?, ?, ?, ?, ?, ?, false, ?, ?)", Statement.RETURN_GENERATED_KEYS);
            ps.setInt(1, ownerUserId);
            ps.setString(2, name);
            ps.setString(3, petType);
            ps.setString(4, breed);
            if (age != null) ps.setInt(5, age); else ps.setNull(5, Types.INTEGER);
            ps.setString(6, vaccineInfo);
            ps.setString(7, photoUrl);
            ps.setLong(8, now);
            ps.setLong(9, now);
            ps.executeUpdate();

            ResultSet keys = ps.getGeneratedKeys();
            keys.next();
            int newId = keys.getInt(1);
            JsonUtil.created(resp, Map.of("petId", newId, "name", name, "petType", petType, "ownerUserId", ownerUserId));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void updatePet(HttpServletRequest req, HttpServletResponse resp, int petId, String role, int userId) throws IOException {
        // Rule: 美容師不可修改
        if ("Groomer".equals(role)) {
            JsonUtil.error(resp, 403, "美容師不可修改寵物資料"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement check = conn.prepareStatement("SELECT owner_user_id FROM pets WHERE id = ?");
            check.setInt(1, petId);
            ResultSet rs = check.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }

            int ownerUserId = rs.getInt("owner_user_id");
            // Rule: 會員只可管理自有寵物資料
            if ("Member".equals(role) && ownerUserId != userId) {
                JsonUtil.error(resp, 403, "無法修改他人寵物資料"); return;
            }

            Map<String, Object> body = JsonUtil.readBody(req);
            StringBuilder sql = new StringBuilder("UPDATE pets SET updated_at = ?");
            List<Object> params = new ArrayList<>();
            params.add(System.currentTimeMillis());

            if (body.containsKey("name")) { sql.append(", name = ?"); params.add(body.get("name")); }
            if (body.containsKey("breed")) { sql.append(", breed = ?"); params.add(body.get("breed")); }
            if (body.containsKey("vaccine_info")) { sql.append(", vaccine_info = ?"); params.add(body.get("vaccine_info")); }
            if (body.containsKey("age")) {
                Object ageObj = body.get("age");
                if (ageObj != null) {
                    int age = Integer.parseInt(ageObj.toString());
                    if (age <= 0) { JsonUtil.badRequest(resp, "年齡須為正整數"); return; }
                    sql.append(", age = ?"); params.add(age);
                }
            }

            sql.append(" WHERE id = ?");
            params.add(petId);

            PreparedStatement update = conn.prepareStatement(sql.toString());
            for (int i = 0; i < params.size(); i++) {
                update.setObject(i + 1, params.get(i));
            }
            update.executeUpdate();

            JsonUtil.ok(resp, Map.of("petId", petId, "message", "更新成功"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 寵物資料管理
     * Rule: 寵物特殊需求（飲食、用藥、行為特性、群養設定）可記錄
     * Rule: 小動物額外可記錄溫濕度偏好與環境需求
     */
    private void upsertSpecialNeeds(HttpServletRequest req, HttpServletResponse resp, int petId, String role, int userId) throws IOException {
        if ("Groomer".equals(role)) {
            JsonUtil.error(resp, 403, "美容師不可修改寵物特殊需求"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // Verify pet ownership
            PreparedStatement check = conn.prepareStatement("SELECT owner_user_id FROM pets WHERE id = ?");
            check.setInt(1, petId);
            ResultSet rs = check.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }
            if ("Member".equals(role) && rs.getInt("owner_user_id") != userId) {
                JsonUtil.error(resp, 403, "無法修改他人寵物資料"); return;
            }

            Map<String, Object> body = JsonUtil.readBody(req);

            // Check if special needs exists
            PreparedStatement existCheck = conn.prepareStatement("SELECT id FROM pet_special_needs WHERE pet_id = ?");
            existCheck.setInt(1, petId);
            ResultSet existRs = existCheck.executeQuery();

            if (existRs.next()) {
                // Update
                PreparedStatement update = conn.prepareStatement(
                    "UPDATE pet_special_needs SET diet_notes=?, medication_name=?, medication_dose=?, " +
                    "medication_frequency=?, behavior_notes=?, can_group_housing=?, env_temp_pref=?, " +
                    "env_humidity_pref=?, env_enrichment_notes=? WHERE pet_id=?");
                setSpecialNeedsParams(update, body, petId, true);
                update.executeUpdate();
            } else {
                // Insert
                PreparedStatement insert = conn.prepareStatement(
                    "INSERT INTO pet_special_needs (pet_id, diet_notes, medication_name, medication_dose, " +
                    "medication_frequency, behavior_notes, can_group_housing, env_temp_pref, env_humidity_pref, env_enrichment_notes) " +
                    "VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)");
                setSpecialNeedsParams(insert, body, petId, false);
                insert.executeUpdate();

                // Update has_special_needs flag
                PreparedStatement flagUpdate = conn.prepareStatement(
                    "UPDATE pets SET has_special_needs = true WHERE id = ?");
                flagUpdate.setInt(1, petId);
                flagUpdate.executeUpdate();
            }

            JsonUtil.ok(resp, Map.of("petId", petId, "message", "特殊需求更新成功"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void getSpecialNeeds(HttpServletResponse resp, int petId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT * FROM pet_special_needs WHERE pet_id = ?");
            ps.setInt(1, petId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.ok(resp, null); return; }

            Map<String, Object> m = new HashMap<>();
            m.put("petId", petId);
            m.put("dietNotes", rs.getString("diet_notes"));
            m.put("medicationName", rs.getString("medication_name"));
            m.put("medicationDose", rs.getString("medication_dose"));
            m.put("medicationFrequency", rs.getString("medication_frequency"));
            m.put("behaviorNotes", rs.getString("behavior_notes"));
            m.put("canGroupHousing", rs.getObject("can_group_housing"));
            m.put("envTempPref", rs.getString("env_temp_pref"));
            m.put("envHumidityPref", rs.getString("env_humidity_pref"));
            m.put("envEnrichmentNotes", rs.getString("env_enrichment_notes"));
            JsonUtil.ok(resp, m);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void setSpecialNeedsParams(PreparedStatement ps, Map<String, Object> body, int petId, boolean isUpdate) throws SQLException {
        int i = isUpdate ? 0 : 1;
        if (!isUpdate) ps.setInt(1, petId);
        ps.setString(i+1, (String) body.get("diet"));
        ps.setString(i+2, (String) body.get("medication_name"));
        ps.setString(i+3, (String) body.get("medication_dose"));
        ps.setString(i+4, (String) body.get("medication_freq"));
        ps.setString(i+5, (String) body.get("behavior"));
        Object gh = body.get("group_housing");
        if (gh != null) ps.setBoolean(i+6, Boolean.parseBoolean(gh.toString()));
        else ps.setNull(i+6, Types.BOOLEAN);
        ps.setString(i+7, (String) body.get("temp_preference"));
        ps.setString(i+8, (String) body.get("humidity_pref"));
        ps.setString(i+9, (String) body.get("env_equipment"));
        if (isUpdate) ps.setInt(i+10, petId);
    }

    /**
     * POST /api/pets/{id}/photo — upload pet photo (multipart/form-data, field "photo")
     * Saved as uploads/pets/{account}-{petId}-{n}.{ext}
     * Returns { photoUrl: "/uploads/pets/..." }
     */
    private void uploadPhoto(HttpServletRequest req, HttpServletResponse resp,
                             int petId, String role, int userId) throws IOException {
        if ("Groomer".equals(role)) { JsonUtil.error(resp, 403, "美容師不可上傳照片"); return; }

        // Verify ownership (Member can only upload for own pets)
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement check = conn.prepareStatement(
                "SELECT owner_user_id FROM pets WHERE id = ?");
            check.setInt(1, petId);
            ResultSet cr = check.executeQuery();
            if (!cr.next()) { JsonUtil.error(resp, 404, "寵物不存在"); return; }
            if ("Member".equals(role) && cr.getInt("owner_user_id") != userId) {
                JsonUtil.error(resp, 403, "無權限"); return;
            }

            // Fetch account for filename
            PreparedStatement accountPs = conn.prepareStatement(
                "SELECT account FROM users WHERE id = ?");
            accountPs.setInt(1, userId);
            ResultSet ar = accountPs.executeQuery();
            String account = ar.next() ? ar.getString("account") : "user" + userId;

            // Parse multipart
            Part part;
            try {
                part = req.getPart("photo");
            } catch (Exception e) {
                JsonUtil.badRequest(resp, "請選擇要上傳的圖片"); return;
            }
            if (part == null || part.getSize() == 0) {
                JsonUtil.badRequest(resp, "請選擇要上傳的圖片"); return;
            }

            // Validate extension
            String submittedName = part.getSubmittedFileName();
            if (submittedName == null) submittedName = "file.jpg";
            String lower = submittedName.toLowerCase();
            String ext;
            if (lower.endsWith(".jpg") || lower.endsWith(".jpeg")) ext = "jpg";
            else if (lower.endsWith(".png")) ext = "png";
            else { JsonUtil.badRequest(resp, "僅支援 JPG / PNG 格式"); return; }

            // Determine sequential index for this pet
            Path uploadDir = Paths.get(UPLOAD_DIR);
            Files.createDirectories(uploadDir);
            String prefix = account + "-" + petId + "-";
            int nextIdx = 1;
            try (DirectoryStream<Path> stream = Files.newDirectoryStream(uploadDir, prefix + "*")) {
                for (Path ignored : stream) nextIdx++;
            } catch (IOException ignored) {}

            String fileName = String.format("%s%05d.%s", prefix, nextIdx, ext);
            Path dest = uploadDir.resolve(fileName);
            try (InputStream in = part.getInputStream()) {
                Files.copy(in, dest, StandardCopyOption.REPLACE_EXISTING);
            }

            String photoUrl = "/" + UPLOAD_DIR + "/" + fileName;

            // Update DB
            PreparedStatement update = conn.prepareStatement(
                "UPDATE pets SET photo_url = ?, updated_at = ? WHERE id = ?");
            update.setString(1, photoUrl);
            update.setLong(2, System.currentTimeMillis());
            update.setInt(3, petId);
            update.executeUpdate();

            JsonUtil.ok(resp, Map.of("photoUrl", photoUrl, "message", "照片上傳成功"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        } catch (Exception e) {
            JsonUtil.error(resp, 500, "上傳失敗: " + e.getMessage());
        }
    }

    private Map<String, Object> petRowToMap(ResultSet rs) throws SQLException {
        Map<String, Object> m = new HashMap<>();
        m.put("id", rs.getInt("id"));
        m.put("ownerUserId", rs.getInt("owner_user_id"));
        m.put("ownerName", rs.getString("owner_name"));
        m.put("name", rs.getString("name"));
        m.put("petType", rs.getString("pet_type"));
        m.put("breed", rs.getString("breed"));
        m.put("age", rs.getObject("age"));
        m.put("vaccineInfo", rs.getString("vaccine_info"));
        m.put("photoUrl", rs.getString("photo_url"));
        m.put("hasSpecialNeeds", rs.getBoolean("has_special_needs"));
        return m;
    }
}
