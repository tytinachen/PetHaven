package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.sql.*;
import java.util.*;

/**
 * Feature: 管理旅宿資源
 * spec/features/管理旅宿資源.feature
 *
 * Rule: 管理員可新增旅宿房間
 * Rule: 房間容量須為正整數（大於等於 1）
 * Rule: 管理員可修改旅宿房間資訊（容量、環境參數）
 * Rule: 管理員可停用旅宿房間
 * Rule: 管理介面可依 pet_type_scope 分組查看各類房間數量
 * Rule: 非管理員不可管理旅宿資源
 */
public class LodgingRoomServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");
        String path = req.getPathInfo();

        if (path != null && path.equals("/stats")) {
            // Rule: 管理介面可依 pet_type_scope 分組查看各類房間數量
            if (!"Administrator".equals(role)) { JsonUtil.error(resp, 403, "無權限"); return; }
            getRoomStats(resp);
        } else if (path != null && path.matches("/\\d+")) {
            getRoom(resp, Integer.parseInt(path.substring(1)));
        } else {
            listRooms(resp);
        }
    }

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");

        // Rule: 非管理員不可管理旅宿資源
        if (!"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅管理員可管理旅宿資源"); return;
        }

        createRoom(req, resp);
    }

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");

        // Rule: 非管理員不可管理旅宿資源
        if (!"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅管理員可管理旅宿資源"); return;
        }

        String path = req.getPathInfo();
        if (path != null && path.matches("/\\d+")) {
            updateRoom(req, resp, Integer.parseInt(path.substring(1)));
        } else if (path != null && path.matches("/\\d+/deactivate")) {
            deactivateRoom(resp, Integer.parseInt(path.split("/")[1]));
        } else if (path != null && path.matches("/\\d+/activate")) {
            activateRoom(resp, Integer.parseInt(path.split("/")[1]));
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    private void listRooms(HttpServletResponse resp) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT * FROM lodging_rooms ORDER BY pet_type_scope, name");
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) list.add(roomRowToMap(rs));
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void getRoom(HttpServletResponse resp, int roomId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement("SELECT * FROM lodging_rooms WHERE id = ?");
            ps.setInt(1, roomId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }
            JsonUtil.ok(resp, roomRowToMap(rs));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void getRoomStats(HttpServletResponse resp) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT pet_type_scope, COUNT(*) as active_count, SUM(capacity) as total_capacity " +
                "FROM lodging_rooms WHERE is_active = true GROUP BY pet_type_scope ORDER BY pet_type_scope");
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> stats = new ArrayList<>();
            while (rs.next()) {
                Map<String, Object> m = new HashMap<>();
                m.put("petTypeScope", rs.getString("pet_type_scope"));
                m.put("activeRoomCount", rs.getInt("active_count"));
                m.put("totalCapacity", rs.getInt("total_capacity"));
                stats.add(m);
            }
            JsonUtil.ok(resp, stats);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * 建立旅宿房間。
     *
     * 兩種模式：
     *   - 單一房間：body 帶 name + pet_type_scope + capacity（沿用舊行為）
     *   - 批次新增同房型：body 帶 name_prefix + start_index + count + pet_type_scope + capacity
     *     會建立 N 間，命名為 {name_prefix}{start_index}, {name_prefix}{start_index+1}, ...
     */
    private void createRoom(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        String petTypeScope = (String) body.get("pet_type_scope");
        Object capacityObj = body.get("capacity");
        Object isActiveObj = body.get("is_active");

        if (petTypeScope == null || capacityObj == null) {
            JsonUtil.badRequest(resp, "pet_type_scope, capacity 為必填"); return;
        }

        int capacity;
        try {
            capacity = Integer.parseInt(capacityObj.toString());
        } catch (NumberFormatException e) {
            JsonUtil.badRequest(resp, "容量須為整數"); return;
        }
        if (capacity < 1) {
            JsonUtil.badRequest(resp, "容量須大於等於 1"); return;
        }

        boolean isActive = isActiveObj == null || Boolean.parseBoolean(isActiveObj.toString());
        String envNotes = (String) body.get("env_notes");

        // 判斷單筆 vs 批次
        String name = (String) body.get("name");
        String namePrefix = (String) body.get("name_prefix");
        Object startObj = body.get("start_index");
        Object countObj = body.get("count");

        List<String> names = new ArrayList<>();
        if (namePrefix != null && startObj != null && countObj != null) {
            int startIdx, count;
            try {
                startIdx = Integer.parseInt(startObj.toString());
                count = Integer.parseInt(countObj.toString());
            } catch (NumberFormatException e) {
                JsonUtil.badRequest(resp, "start_index 與 count 須為整數"); return;
            }
            if (count < 1 || count > 50) {
                JsonUtil.badRequest(resp, "一次最多可建立 50 間房間"); return;
            }
            for (int i = 0; i < count; i++) {
                names.add(namePrefix + (startIdx + i));
            }
        } else if (name != null && !name.isBlank()) {
            names.add(name);
        } else {
            JsonUtil.badRequest(resp, "請提供 name，或 name_prefix + start_index + count"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            conn.setAutoCommit(false);
            try {
                PreparedStatement ps = conn.prepareStatement(
                    "INSERT INTO lodging_rooms (name, pet_type_scope, capacity, is_active, env_notes) VALUES (?, ?, ?, ?, ?)",
                    Statement.RETURN_GENERATED_KEYS);
                List<Map<String, Object>> created = new ArrayList<>();
                for (String n : names) {
                    ps.setString(1, n);
                    ps.setString(2, petTypeScope);
                    ps.setInt(3, capacity);
                    ps.setBoolean(4, isActive);
                    ps.setString(5, envNotes);
                    ps.executeUpdate();
                    ResultSet keys = ps.getGeneratedKeys();
                    if (keys.next()) {
                        Map<String, Object> m = new HashMap<>();
                        m.put("roomId", keys.getInt(1));
                        m.put("name", n);
                        created.add(m);
                    }
                }
                conn.commit();
                JsonUtil.created(resp, Map.of(
                    "petTypeScope", petTypeScope,
                    "capacity", capacity,
                    "created", created,
                    "count", created.size()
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

    private void updateRoom(HttpServletRequest req, HttpServletResponse resp, int roomId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);

        try (Connection conn = DatabasePool.getConnection()) {
            StringBuilder sql = new StringBuilder("UPDATE lodging_rooms SET id = id");
            List<Object> params = new ArrayList<>();

            if (body.containsKey("capacity")) {
                int cap = Integer.parseInt(body.get("capacity").toString());
                if (cap < 1) { JsonUtil.badRequest(resp, "容量須大於等於 1"); return; }
                sql.append(", capacity = ?"); params.add(cap);
            }
            if (body.containsKey("env_notes")) { sql.append(", env_notes = ?"); params.add(body.get("env_notes")); }
            if (body.containsKey("name")) { sql.append(", name = ?"); params.add(body.get("name")); }

            sql.append(" WHERE id = ?");
            params.add(roomId);

            PreparedStatement ps = conn.prepareStatement(sql.toString());
            for (int i = 0; i < params.size(); i++) ps.setObject(i + 1, params.get(i));
            int rows = ps.executeUpdate();
            if (rows == 0) { JsonUtil.notFound(resp); return; }

            JsonUtil.ok(resp, Map.of("roomId", roomId, "message", "更新成功"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void deactivateRoom(HttpServletResponse resp, int roomId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement("UPDATE lodging_rooms SET is_active = false WHERE id = ?");
            ps.setInt(1, roomId);
            int rows = ps.executeUpdate();
            if (rows == 0) { JsonUtil.notFound(resp); return; }
            JsonUtil.ok(resp, Map.of("roomId", roomId, "isActive", false));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /** Rule: 管理員可重新啟用已停用的旅宿房間 */
    private void activateRoom(HttpServletResponse resp, int roomId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement("UPDATE lodging_rooms SET is_active = true WHERE id = ?");
            ps.setInt(1, roomId);
            int rows = ps.executeUpdate();
            if (rows == 0) { JsonUtil.notFound(resp); return; }
            JsonUtil.ok(resp, Map.of("roomId", roomId, "isActive", true));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private Map<String, Object> roomRowToMap(ResultSet rs) throws SQLException {
        Map<String, Object> m = new HashMap<>();
        m.put("id", rs.getInt("id"));
        m.put("name", rs.getString("name"));
        m.put("petTypeScope", rs.getString("pet_type_scope"));
        m.put("capacity", rs.getInt("capacity"));
        m.put("isActive", rs.getBoolean("is_active"));
        m.put("envNotes", rs.getString("env_notes"));
        return m;
    }
}
