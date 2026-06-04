package com.pethaven.servlet;

import com.pethaven.util.DatabasePool;
import com.pethaven.util.JsonUtil;
import jakarta.servlet.http.*;

import java.io.IOException;
import java.sql.*;
import java.util.*;

/**
 * Feature: 管理服務項目
 * spec/features/管理服務項目.feature
 *
 * Rule: 管理員可新增服務項目
 * Rule: 管理員可修改服務項目資訊
 * Rule: 管理員可停用服務項目
 * Rule: 管理員可設定服務項目適用的寵物類型
 * Rule: 非管理員不可管理服務項目
 */
public class ServiceServlet extends HttpServlet {

    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String path = req.getPathInfo();
        String role = (String) req.getAttribute("role");
        int userId = (int) req.getAttribute("userId");

        if (path == null || path.equals("/")) {
            listServices(req, resp, role, userId);
        } else if (path.matches("/\\d+")) {
            getService(resp, Integer.parseInt(path.substring(1)));
        } else if (path.equals("/available")) {
            getAvailableServices(req, resp);
        } else if (path.equals("/available-slots")) {
            getAvailableSlots(req, resp);
        } else if (path.equals("/available-dates")) {
            getAvailableDates(req, resp);
        } else if (path.equals("/lodging-dates")) {
            getLodgingDates(req, resp);
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    @Override
    protected void doPost(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");

        // Rule: 非管理員不可管理服務項目
        if (!"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅管理員可管理服務項目"); return;
        }

        createService(req, resp);
    }

    @Override
    protected void doPut(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String role = (String) req.getAttribute("role");

        // Rule: 非管理員不可管理服務項目
        if (!"Administrator".equals(role)) {
            JsonUtil.error(resp, 403, "僅管理員可管理服務項目"); return;
        }

        String path = req.getPathInfo();
        if (path != null && path.matches("/\\d+")) {
            updateService(req, resp, Integer.parseInt(path.substring(1)));
        } else if (path != null && path.matches("/\\d+/deactivate")) {
            deactivateService(resp, Integer.parseInt(path.split("/")[1]));
        } else if (path != null && path.matches("/\\d+/activate")) {
            activateService(resp, Integer.parseInt(path.split("/")[1]));
        } else if (path != null && path.matches("/\\d+/pet-types")) {
            updatePetTypes(req, resp, Integer.parseInt(path.split("/")[1]));
        } else {
            JsonUtil.error(resp, 404, "路徑不存在");
        }
    }

    private void listServices(HttpServletRequest req, HttpServletResponse resp, String role, int userId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            String sql = "SELECT s.*, array_agg(spt.pet_type) as pet_types FROM services s " +
                "LEFT JOIN service_pet_types spt ON s.id = spt.service_id " +
                "GROUP BY s.id ORDER BY s.service_type, s.name";
            PreparedStatement ps = conn.prepareStatement(sql);
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) list.add(serviceRowToMap(rs));
            JsonUtil.ok(resp, list);
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void getService(HttpServletResponse resp, int serviceId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "SELECT s.*, array_agg(spt.pet_type) as pet_types FROM services s " +
                "LEFT JOIN service_pet_types spt ON s.id = spt.service_id WHERE s.id = ? GROUP BY s.id");
            ps.setInt(1, serviceId);
            ResultSet rs = ps.executeQuery();
            if (!rs.next()) { JsonUtil.notFound(resp); return; }
            JsonUtil.ok(resp, serviceRowToMap(rs));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 建立預約
     * Rule: 系統依寵物類型自動篩選可用服務項目
     */
    private void getAvailableServices(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String petIdParam = req.getParameter("pet_id");
        if (petIdParam == null) { JsonUtil.badRequest(resp, "pet_id 為必填"); return; }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement petPs = conn.prepareStatement("SELECT pet_type FROM pets WHERE id = ?");
            petPs.setInt(1, Integer.parseInt(petIdParam));
            ResultSet petRs = petPs.executeQuery();
            if (!petRs.next()) { JsonUtil.notFound(resp); return; }
            String petType = petRs.getString("pet_type");

            PreparedStatement ps = conn.prepareStatement(
                "SELECT s.*, array_agg(spt2.pet_type) as pet_types FROM services s " +
                "JOIN service_pet_types spt ON s.id = spt.service_id AND spt.pet_type = ? " +
                "LEFT JOIN service_pet_types spt2 ON s.id = spt2.service_id " +
                "WHERE s.is_active = true GROUP BY s.id ORDER BY s.service_type, s.name");
            ps.setString(1, petType);
            ResultSet rs = ps.executeQuery();
            List<Map<String, Object>> list = new ArrayList<>();
            while (rs.next()) list.add(serviceRowToMap(rs));
            JsonUtil.ok(resp, Map.of("petType", petType, "services", list));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * Feature: 建立預約
     * Rule: 篩出可用服務後，系統再與美容師可用時段取交集，以服務時長為間隔產生固定預約時段
     * Rule: 旅宿＋美容時，美容時段必須落在住宿區間內
     *
     * Query params:
     *   pet_id   (required)
     *   date     (required, yyyy-MM-dd)
     *   check_in_at   (optional, yyyy-MM-ddTHH:mm — lodging window start)
     *   check_out_at  (optional, yyyy-MM-ddTHH:mm — lodging window end)
     */
    private void getAvailableSlots(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String petIdParam      = req.getParameter("pet_id");
        String dateParam       = req.getParameter("date");
        String checkInParam    = req.getParameter("check_in_at");
        String checkOutParam   = req.getParameter("check_out_at");
        String serviceIdsParam = req.getParameter("service_ids"); // comma-separated service IDs

        if (petIdParam == null || dateParam == null) {
            JsonUtil.badRequest(resp, "pet_id 與 date 為必填"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // Get pet type
            PreparedStatement petPs = conn.prepareStatement("SELECT pet_type FROM pets WHERE id = ?");
            petPs.setInt(1, Integer.parseInt(petIdParam));
            ResultSet petRs = petPs.executeQuery();
            if (!petRs.next()) { JsonUtil.notFound(resp); return; }
            String petType = petRs.getString("pet_type");

            // Parse date
            java.time.LocalDate localDate = java.time.LocalDate.parse(dateParam);
            int weekday = localDate.getDayOfWeek().getValue() % 7; // 0=Sunday

            // Parse lodging window (for 旅宿+美容 constraint)
            // Window: grooming must start on `dateParam` within [windowStart, windowEnd)
            java.time.LocalTime windowStart = null;
            java.time.LocalTime windowEnd   = null;
            if (checkInParam != null && checkOutParam != null && !checkInParam.isBlank() && !checkOutParam.isBlank()) {
                try {
                    java.time.LocalDateTime ci = java.time.LocalDateTime.parse(checkInParam);
                    java.time.LocalDateTime co = java.time.LocalDateTime.parse(checkOutParam);
                    // Only apply window if selected date falls within lodging period
                    if (!localDate.isBefore(ci.toLocalDate()) && !localDate.isAfter(co.toLocalDate())) {
                        // Earliest start: check-in time if same day, else 00:00
                        windowStart = localDate.equals(ci.toLocalDate()) ? ci.toLocalTime() : java.time.LocalTime.of(0, 0);
                        // Latest end: check-out time if same day, else 23:59
                        windowEnd   = localDate.equals(co.toLocalDate()) ? co.toLocalTime() : java.time.LocalTime.of(23, 59);
                    } else {
                        // Selected date is outside lodging window — no slots
                        JsonUtil.ok(resp, Map.of("date", dateParam, "petType", petType, "slots", List.of()));
                        return;
                    }
                } catch (Exception ignored) {}
            }

            // Get groomer working windows + service duration for this pet type.
            // If specific service_ids are passed, use MAX duration among those services;
            // otherwise fall back to MIN duration across all groomer services for this pet type.
            ResultSet rs = null;
            if (serviceIdsParam != null && !serviceIdsParam.isBlank()) {
                // Build safe IN clause from numeric IDs only
                String[] parts = serviceIdsParam.split(",");
                StringBuilder inClause = new StringBuilder();
                for (String part : parts) {
                    try { Integer.parseInt(part.trim()); } catch (NumberFormatException e) { continue; }
                    if (inClause.length() > 0) inClause.append(',');
                    inClause.append(part.trim());
                }
                if (inClause.length() == 0) inClause.append("0");
                PreparedStatement ps = conn.prepareStatement(
                    "SELECT DISTINCT u.id as groomer_id, u.name as groomer_name, " +
                    "gs.slot_start, gs.slot_end, MAX(s.duration_min) as min_duration " +
                    "FROM users u " +
                    "JOIN groomer_slots gs ON u.id = gs.groomer_user_id AND gs.weekday = ? AND gs.is_active = true " +
                    "JOIN groomer_services gsvc ON u.id = gsvc.groomer_user_id " +
                    "JOIN services s ON gsvc.service_id = s.id AND s.is_active = true AND s.id IN (" + inClause + ") " +
                    "JOIN service_pet_types spt ON s.id = spt.service_id AND spt.pet_type = ? " +
                    "WHERE u.role = 'Groomer' AND u.account_status = '啟用' " +
                    "GROUP BY u.id, u.name, gs.slot_start, gs.slot_end " +
                    "ORDER BY gs.slot_start");
                ps.setInt(1, weekday);
                ps.setString(2, petType);
                rs = ps.executeQuery();
            } else {
                PreparedStatement ps = conn.prepareStatement(
                    "SELECT DISTINCT u.id as groomer_id, u.name as groomer_name, " +
                    "gs.slot_start, gs.slot_end, MIN(s.duration_min) as min_duration " +
                    "FROM users u " +
                    "JOIN groomer_slots gs ON u.id = gs.groomer_user_id AND gs.weekday = ? AND gs.is_active = true " +
                    "JOIN groomer_services gsvc ON u.id = gsvc.groomer_user_id " +
                    "JOIN services s ON gsvc.service_id = s.id AND s.is_active = true " +
                    "JOIN service_pet_types spt ON s.id = spt.service_id AND spt.pet_type = ? " +
                    "WHERE u.role = 'Groomer' AND u.account_status = '啟用' " +
                    "GROUP BY u.id, u.name, gs.slot_start, gs.slot_end " +
                    "ORDER BY gs.slot_start");
                ps.setInt(1, weekday);
                ps.setString(2, petType);
                rs = ps.executeQuery();
            }

            // Pre-fetch all active groomer resource_locks for the requested date (midnight–midnight epoch range)
            java.time.ZoneId zone = java.time.ZoneId.of("Asia/Taipei");
            long dayStartEpoch = localDate.atStartOfDay(zone).toInstant().toEpochMilli();
            long dayEndEpoch   = localDate.plusDays(1).atStartOfDay(zone).toInstant().toEpochMilli();
            // Map<groomerId, List<long[]{start_at, end_at}>>
            java.util.Map<Integer, List<long[]>> groomerLocks = new HashMap<>();
            PreparedStatement lockPs = conn.prepareStatement(
                "SELECT resource_id, start_at, end_at FROM resource_locks " +
                "WHERE lock_type = 'groomer' AND deleted_at IS NULL " +
                "AND start_at < ? AND end_at > ?");
            lockPs.setLong(1, dayEndEpoch);
            lockPs.setLong(2, dayStartEpoch);
            ResultSet lockRs = lockPs.executeQuery();
            while (lockRs.next()) {
                int gid = lockRs.getInt("resource_id");
                groomerLocks.computeIfAbsent(gid, k -> new ArrayList<>())
                            .add(new long[]{lockRs.getLong("start_at"), lockRs.getLong("end_at")});
            }

            // 同一隻寵物未結案預約的所有 service_items 時段（避免同寵物時段互撞）。
            // 只看 status ∈ {待服務, 服務完成_待交付, 待客戶確認}，且 item_status 不為 '已取消'
            List<long[]> petBusy = new ArrayList<>();
            PreparedStatement petBusyPs = conn.prepareStatement(
                "SELECT i.start_at, i.end_at FROM appointment_service_items i " +
                "JOIN appointments a ON i.appointment_id = a.id " +
                "WHERE a.pet_id = ? " +
                "AND a.status IN ('待服務', '服務完成_待交付', '待客戶確認') " +
                "AND i.item_status <> '已取消' " +
                "AND i.start_at IS NOT NULL AND i.end_at IS NOT NULL " +
                "AND i.start_at < ? AND i.end_at > ?");
            petBusyPs.setInt(1, Integer.parseInt(petIdParam));
            petBusyPs.setLong(2, dayEndEpoch);
            petBusyPs.setLong(3, dayStartEpoch);
            ResultSet petBusyRs = petBusyPs.executeQuery();
            while (petBusyRs.next()) {
                petBusy.add(new long[]{petBusyRs.getLong("start_at"), petBusyRs.getLong("end_at")});
            }

            long nowMillis = java.time.Instant.now().toEpochMilli();

            // Generate fixed appointment slots per groomer, marking booked ones
            List<Map<String, Object>> slots = new ArrayList<>();
            while (rs != null && rs.next()) {
                int groomerId   = rs.getInt("groomer_id");
                String groomerName = rs.getString("groomer_name");
                String slotStartStr = rs.getString("slot_start");
                String slotEndStr   = rs.getString("slot_end");
                int minDuration = rs.getInt("min_duration");
                // If duration is 0 or NULL (no matching service found), skip this groomer window
                if (minDuration <= 0) continue;

                java.time.LocalTime workStart = java.time.LocalTime.parse(slotStartStr);
                java.time.LocalTime workEnd   = java.time.LocalTime.parse(slotEndStr);

                // Service duration + 30-min mandatory cleaning/disinfection break between slots
                int interval = minDuration + 30;

                // Apply lodging window constraint if present
                java.time.LocalTime effectiveStart = workStart;
                java.time.LocalTime effectiveEnd   = workEnd;
                if (windowStart != null) {
                    if (windowStart.isAfter(effectiveStart)) effectiveStart = windowStart;
                    if (windowEnd.isBefore(effectiveEnd))   effectiveEnd   = windowEnd;
                }
                if (!effectiveStart.isBefore(effectiveEnd)) continue;

                // 午休時段（12:00–13:00），會員可預約時段須跳過
                final java.time.LocalTime LUNCH_START = java.time.LocalTime.of(12, 0);
                final java.time.LocalTime LUNCH_END   = java.time.LocalTime.of(13, 0);

                List<long[]> locks = groomerLocks.getOrDefault(groomerId, List.of());
                java.time.LocalTime cursor = effectiveStart;
                while (!cursor.plusMinutes(minDuration).isAfter(effectiveEnd)) {
                    java.time.LocalTime svcEnd = cursor.plusMinutes(minDuration);
                    // 若服務時段與午休 12:00–13:00 有重疊，跳到 13:00 重試
                    if (cursor.isBefore(LUNCH_END) && svcEnd.isAfter(LUNCH_START)) {
                        cursor = LUNCH_END;
                        continue;
                    }
                    long slotStartEpoch = localDate.atTime(cursor).atZone(zone).toInstant().toEpochMilli();
                    long slotEndEpoch   = localDate.atTime(svcEnd).atZone(zone).toInstant().toEpochMilli();
                    // 建立預約時，新服務佔用的鎖會延伸到服務結束後 30 分鐘（清潔 buffer），
                    // 衝突檢查也用這個含 buffer 的區間。此處 booked 判斷必須用同一口徑，
                    // 否則「服務結束後 0–30 分鐘內就有既有預約」的時段會在選位時顯示可選，
                    // 但確認時被後端以「美容師在該時段已有預約」擋下。
                    long slotLockEndEpoch = slotEndEpoch + 30L * 60L * 1000L;
                    // Skip slots that have already passed
                    if (slotEndEpoch <= nowMillis) { cursor = cursor.plusMinutes(interval); continue; }
                    boolean booked = locks.stream().anyMatch(l -> l[0] < slotLockEndEpoch && l[1] > slotStartEpoch);
                    // 與同寵物未結案預約是否互撞？
                    boolean petConflict = !booked && petBusy.stream()
                        .anyMatch(b -> b[0] < slotEndEpoch && b[1] > slotStartEpoch);

                    // Bookable / booked / pet_conflict service slot
                    Map<String, Object> slot = new HashMap<>();
                    slot.put("groomerId", groomerId);
                    slot.put("groomerName", groomerName);
                    slot.put("slotStart", cursor.toString());
                    slot.put("slotEnd", svcEnd.toString());
                    if (booked) {
                        slot.put("type", "booked");
                    } else if (petConflict) {
                        slot.put("type", "pet_conflict");
                        slot.put("conflictReason", "與此寵物其他服務時間衝突");
                    } else {
                        slot.put("type", "bookable");
                    }
                    slots.add(slot);

                    // 30-min cleaning buffer after service (only if next slot fits within window)
                    java.time.LocalTime bufEnd = svcEnd.plusMinutes(30);
                    // 若 buffer 跨入午休區段，clip 到 12:00；buffer 起點若已在午休內則不顯示
                    if (!svcEnd.isBefore(LUNCH_START) && svcEnd.isBefore(LUNCH_END)) {
                        // buffer 起點落在午休，整段不顯示
                    } else {
                        if (svcEnd.isBefore(LUNCH_START) && bufEnd.isAfter(LUNCH_START)) {
                            bufEnd = LUNCH_START;
                        }
                        if (!bufEnd.isAfter(effectiveEnd) || svcEnd.isBefore(effectiveEnd)) {
                            // Show buffer if there is another bookable slot after it OR it's the last slot
                            java.time.LocalTime nextCursor = cursor.plusMinutes(interval);
                            boolean hasNext = !nextCursor.plusMinutes(minDuration).isAfter(effectiveEnd);
                            // Always show buffer between slots; after last slot only if buffer fits in window
                            if (hasNext || !bufEnd.isAfter(effectiveEnd)) {
                                Map<String, Object> buf = new HashMap<>();
                                buf.put("groomerId", groomerId);
                                buf.put("groomerName", groomerName);
                                buf.put("slotStart", svcEnd.toString());
                                buf.put("slotEnd", bufEnd.isAfter(effectiveEnd) ? effectiveEnd.toString() : bufEnd.toString());
                                buf.put("type", "buffer");
                                slots.add(buf);
                            }
                        }
                    }

                    cursor = cursor.plusMinutes(interval);
                }
            }
            JsonUtil.ok(resp, Map.of("date", dateParam, "petType", petType, "slots", slots));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * GET /services/available-dates?pet_id=&year=&month=
     * 回傳當月每天狀態：available / no_slots / past
     */
    private void getAvailableDates(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String petIdParam = req.getParameter("pet_id");
        String yearParam  = req.getParameter("year");
        String monthParam = req.getParameter("month");

        if (petIdParam == null || yearParam == null || monthParam == null) {
            JsonUtil.badRequest(resp, "pet_id, year, month 為必填"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement petPs = conn.prepareStatement("SELECT pet_type FROM pets WHERE id = ?");
            petPs.setInt(1, Integer.parseInt(petIdParam));
            ResultSet petRs = petPs.executeQuery();
            if (!petRs.next()) { JsonUtil.notFound(resp); return; }
            String petType = petRs.getString("pet_type");

            int year  = Integer.parseInt(yearParam);
            int month = Integer.parseInt(monthParam);
            java.time.YearMonth ym = java.time.YearMonth.of(year, month);
            java.time.LocalDate today = java.time.LocalDate.now(java.time.ZoneId.of("Asia/Taipei"));
            java.time.ZoneId zone = java.time.ZoneId.of("Asia/Taipei");
            long nowMillis = java.time.Instant.now().toEpochMilli();

            // Pre-fetch all groomer working schedules that can serve this pet type
            // weekday -> list of (groomerId, workStart, workEnd, duration)
            PreparedStatement schedPs = conn.prepareStatement(
                "SELECT DISTINCT u.id as groomer_id, gs.weekday, gs.slot_start, gs.slot_end, MIN(s.duration_min) as duration " +
                "FROM users u " +
                "JOIN groomer_slots gs ON u.id = gs.groomer_user_id AND gs.is_active = true " +
                "JOIN groomer_services gsvc ON u.id = gsvc.groomer_user_id " +
                "JOIN services s ON gsvc.service_id = s.id AND s.is_active = true " +
                "JOIN service_pet_types spt ON s.id = spt.service_id AND spt.pet_type = ? " +
                "WHERE u.role = 'Groomer' AND u.account_status = '啟用' " +
                "GROUP BY u.id, gs.weekday, gs.slot_start, gs.slot_end");
            schedPs.setString(1, petType);
            ResultSet schedRs = schedPs.executeQuery();

            // weekday -> list of groomer windows
            java.util.Map<Integer, List<int[]>> schedByWeekday = new HashMap<>(); // [groomerId, workStartMin, workEndMin, duration]
            while (schedRs.next()) {
                int wd = schedRs.getInt("weekday");
                int gid = schedRs.getInt("groomer_id");
                java.time.LocalTime ws = java.time.LocalTime.parse(schedRs.getString("slot_start"));
                java.time.LocalTime we = java.time.LocalTime.parse(schedRs.getString("slot_end"));
                int dur = schedRs.getInt("duration");
                if (dur <= 0) continue;
                schedByWeekday.computeIfAbsent(wd, k -> new ArrayList<>())
                    .add(new int[]{gid, ws.getHour() * 60 + ws.getMinute(), we.getHour() * 60 + we.getMinute(), dur});
            }

            // Pre-fetch all locks for the whole month
            long monthStart = ym.atDay(1).atStartOfDay(zone).toInstant().toEpochMilli();
            long monthEnd   = ym.atEndOfMonth().plusDays(1).atStartOfDay(zone).toInstant().toEpochMilli();
            // Map<groomerId, List<long[]{start_at, end_at}>>
            java.util.Map<Integer, List<long[]>> groomerLocks = new HashMap<>();
            PreparedStatement lockPs = conn.prepareStatement(
                "SELECT resource_id, start_at, end_at FROM resource_locks " +
                "WHERE lock_type = 'groomer' AND deleted_at IS NULL AND start_at < ? AND end_at > ?");
            lockPs.setLong(1, monthEnd);
            lockPs.setLong(2, monthStart);
            ResultSet lockRs = lockPs.executeQuery();
            while (lockRs.next()) {
                int gid = lockRs.getInt("resource_id");
                groomerLocks.computeIfAbsent(gid, k -> new ArrayList<>())
                    .add(new long[]{lockRs.getLong("start_at"), lockRs.getLong("end_at")});
            }

            // 同寵物在整個月內未結案預約的時段（避免月曆顯示某日「可預約」但實際全衝突）
            List<long[]> petBusy = new ArrayList<>();
            PreparedStatement petBusyPs = conn.prepareStatement(
                "SELECT i.start_at, i.end_at FROM appointment_service_items i " +
                "JOIN appointments a ON i.appointment_id = a.id " +
                "WHERE a.pet_id = ? " +
                "AND a.status IN ('待服務', '服務完成_待交付', '待客戶確認') " +
                "AND i.item_status <> '已取消' " +
                "AND i.start_at IS NOT NULL AND i.end_at IS NOT NULL " +
                "AND i.start_at < ? AND i.end_at > ?");
            petBusyPs.setInt(1, Integer.parseInt(petIdParam));
            petBusyPs.setLong(2, monthEnd);
            petBusyPs.setLong(3, monthStart);
            ResultSet petBusyRs = petBusyPs.executeQuery();
            while (petBusyRs.next()) {
                petBusy.add(new long[]{petBusyRs.getLong("start_at"), petBusyRs.getLong("end_at")});
            }

            List<Map<String, Object>> days = new ArrayList<>();
            for (int d = 1; d <= ym.lengthOfMonth(); d++) {
                java.time.LocalDate date = ym.atDay(d);
                Map<String, Object> entry = new HashMap<>();
                entry.put("date", date.toString());

                if (date.isBefore(today)) {
                    entry.put("status", "past");
                    days.add(entry);
                    continue;
                }

                int weekday = date.getDayOfWeek().getValue() % 7; // 0=Sun
                List<int[]> windows = schedByWeekday.get(weekday);
                if (windows == null || windows.isEmpty()) {
                    entry.put("status", "no_resource");
                    days.add(entry);
                    continue;
                }

                // Check if at least one slot is available (not booked, not pet-conflict, not in the past)
                boolean hasAvailable = false;
                outer:
                for (int[] w : windows) {
                    int gid = w[0];
                    int workStartMin = w[1];
                    int workEndMin   = w[2];
                    int dur          = w[3];
                    int interval     = dur + 30;
                    List<long[]> locks = groomerLocks.getOrDefault(gid, List.of());

                    int cursor = workStartMin;
                    while (cursor + dur <= workEndMin) {
                        long slotStartMs = date.atTime(cursor / 60, cursor % 60).atZone(zone).toInstant().toEpochMilli();
                        long slotEndMs   = date.atTime((cursor + dur) / 60, (cursor + dur) % 60).atZone(zone).toInstant().toEpochMilli();
                        // Skip past slots
                        if (slotEndMs <= nowMillis) { cursor += interval; continue; }
                        boolean booked = false;
                        for (long[] l : locks) {
                            if (l[0] < slotEndMs && l[1] > slotStartMs) { booked = true; break; }
                        }
                        boolean petConflict = false;
                        if (!booked) {
                            for (long[] b : petBusy) {
                                if (b[0] < slotEndMs && b[1] > slotStartMs) { petConflict = true; break; }
                            }
                        }
                        if (!booked && !petConflict) { hasAvailable = true; break outer; }
                        cursor += interval;
                    }
                }

                entry.put("status", hasAvailable ? "available" : "no_slots");
                days.add(entry);
            }

            JsonUtil.ok(resp, Map.of("year", year, "month", month, "petType", petType, "days", days));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    /**
     * GET /services/lodging-dates?pet_id=&year=&month=
     * 旅宿房間可用性：回傳該寵物類型在當月每天作為「入住日」是否還有空房。
     * 每天狀態：available / no_resource（全房客滿或公休/維修）/ past。
     *
     * 入住日 D 對應一晚的住宿區間 = [D 15:00, D+1 11:00 + 30 分鐘清潔 buffer)，
     * 與 AppointmentServlet 建立旅宿時的 room lock 區間口徑一致。某房間若在此區間
     * 有未刪除的 room lock、或被「場館公休 / 房間維修」覆蓋，即視為不可用；
     * 當該寵物類型所有 is_active 房間都不可用時，該日標為 no_resource。
     */
    private void getLodgingDates(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        String petIdParam = req.getParameter("pet_id");
        String yearParam  = req.getParameter("year");
        String monthParam = req.getParameter("month");
        if (petIdParam == null || yearParam == null || monthParam == null) {
            JsonUtil.badRequest(resp, "pet_id, year, month 為必填"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement petPs = conn.prepareStatement("SELECT pet_type FROM pets WHERE id = ?");
            petPs.setInt(1, Integer.parseInt(petIdParam));
            ResultSet petRs = petPs.executeQuery();
            if (!petRs.next()) { JsonUtil.notFound(resp); return; }
            String petType = petRs.getString("pet_type");

            int year  = Integer.parseInt(yearParam);
            int month = Integer.parseInt(monthParam);
            java.time.YearMonth ym = java.time.YearMonth.of(year, month);
            java.time.ZoneId zone = java.time.ZoneId.of("Asia/Taipei");
            java.time.LocalDate today = java.time.LocalDate.now(zone);

            // 該寵物類型可用房間
            List<Integer> roomIds = new ArrayList<>();
            PreparedStatement roomPs = conn.prepareStatement(
                "SELECT id FROM lodging_rooms WHERE pet_type_scope = ? AND is_active = true");
            roomPs.setString(1, petType);
            ResultSet roomRs = roomPs.executeQuery();
            while (roomRs.next()) roomIds.add(roomRs.getInt("id"));

            long bufferMs = 30L * 60L * 1000L;
            List<Map<String, Object>> days = new ArrayList<>();

            for (int d = 1; d <= ym.lengthOfMonth(); d++) {
                java.time.LocalDate date = ym.atDay(d);
                String dateStr = date.toString();
                if (date.isBefore(today)) {
                    days.add(Map.of("date", dateStr, "status", "past"));
                    continue;
                }
                if (roomIds.isEmpty()) {
                    days.add(Map.of("date", dateStr, "status", "no_resource"));
                    continue;
                }
                // 該入住日的一晚住宿區間（含 buffer）
                long winStart = date.atTime(15, 0).atZone(zone).toInstant().toEpochMilli();
                long winEnd   = date.plusDays(1).atTime(11, 0).atZone(zone).toInstant().toEpochMilli() + bufferMs;

                // 計算有多少房間在此區間「不可用」（被 lock 或 closure 覆蓋）
                PreparedStatement busyPs = conn.prepareStatement(
                    "SELECT COUNT(*) FROM lodging_rooms r WHERE r.pet_type_scope = ? AND r.is_active = true " +
                    "AND ( EXISTS (SELECT 1 FROM resource_locks l WHERE l.lock_type = 'room' AND l.resource_id = r.id " +
                    "        AND l.deleted_at IS NULL AND l.start_at < ? AND l.end_at > ?) " +
                    "   OR EXISTS (SELECT 1 FROM resource_closures c WHERE c.cancelled_at IS NULL " +
                    "        AND c.start_at < ? AND c.end_at > ? " +
                    "        AND (c.target_kind = 'all' OR (c.target_kind = 'lodging_room' AND c.target_id = r.id))) )");
                busyPs.setString(1, petType);
                busyPs.setLong(2, winEnd);   busyPs.setLong(3, winStart);
                busyPs.setLong(4, winEnd);   busyPs.setLong(5, winStart);
                ResultSet busyRs = busyPs.executeQuery();
                busyRs.next();
                int busy = busyRs.getInt(1);

                String status = (busy >= roomIds.size()) ? "no_resource" : "available";
                days.add(Map.of("date", dateStr, "status", status));
            }

            JsonUtil.ok(resp, Map.of("year", year, "month", month, "petType", petType, "days", days));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void createService(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        String serviceType = (String) body.get("service_type");
        String name = (String) body.get("name");
        Object durationObj = body.get("duration_min");
        Object priceObj = body.get("price");
        Object isActiveObj = body.get("is_active");

        if (serviceType == null || name == null || durationObj == null || priceObj == null) {
            JsonUtil.badRequest(resp, "必填欄位缺少"); return;
        }

        boolean isActive = isActiveObj == null || Boolean.parseBoolean(isActiveObj.toString());

        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement(
                "INSERT INTO services (service_type, name, duration_min, price, is_active) VALUES (?, ?, ?, ?, ?)",
                Statement.RETURN_GENERATED_KEYS);
            ps.setString(1, serviceType);
            ps.setString(2, name);
            ps.setInt(3, Integer.parseInt(durationObj.toString()));
            ps.setInt(4, Integer.parseInt(priceObj.toString()));
            ps.setBoolean(5, isActive);
            ps.executeUpdate();

            ResultSet keys = ps.getGeneratedKeys();
            keys.next();
            int newId = keys.getInt(1);

            // Handle pet types if provided
            Object petTypesObj = body.get("pet_types");
            if (petTypesObj instanceof List<?> petTypesList) {
                for (Object pt : petTypesList) {
                    PreparedStatement ptPs = conn.prepareStatement(
                        "INSERT INTO service_pet_types (service_id, pet_type) VALUES (?, ?) ON CONFLICT DO NOTHING");
                    ptPs.setInt(1, newId);
                    ptPs.setString(2, pt.toString());
                    ptPs.executeUpdate();
                }
            }

            JsonUtil.created(resp, Map.of("serviceId", newId, "name", name, "isActive", isActive));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void updateService(HttpServletRequest req, HttpServletResponse resp, int serviceId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);

        try (Connection conn = DatabasePool.getConnection()) {
            StringBuilder sql = new StringBuilder("UPDATE services SET id = id");
            List<Object> params = new ArrayList<>();

            if (body.containsKey("name")) { sql.append(", name = ?"); params.add(body.get("name")); }
            if (body.containsKey("price")) { sql.append(", price = ?"); params.add(Integer.parseInt(body.get("price").toString())); }
            if (body.containsKey("duration_min")) { sql.append(", duration_min = ?"); params.add(Integer.parseInt(body.get("duration_min").toString())); }
            if (body.containsKey("is_active")) { sql.append(", is_active = ?"); params.add(Boolean.parseBoolean(body.get("is_active").toString())); }

            sql.append(" WHERE id = ?");
            params.add(serviceId);

            PreparedStatement ps = conn.prepareStatement(sql.toString());
            for (int i = 0; i < params.size(); i++) {
                ps.setObject(i + 1, params.get(i));
            }
            int rows = ps.executeUpdate();
            if (rows == 0) { JsonUtil.notFound(resp); return; }

            JsonUtil.ok(resp, Map.of("serviceId", serviceId, "message", "更新成功"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void deactivateService(HttpServletResponse resp, int serviceId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement("UPDATE services SET is_active = false WHERE id = ?");
            ps.setInt(1, serviceId);
            int rows = ps.executeUpdate();
            if (rows == 0) { JsonUtil.notFound(resp); return; }
            JsonUtil.ok(resp, Map.of("serviceId", serviceId, "isActive", false));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    // Rule: 管理員可重新啟用先前停用的服務項目
    private void activateService(HttpServletResponse resp, int serviceId) throws IOException {
        try (Connection conn = DatabasePool.getConnection()) {
            PreparedStatement ps = conn.prepareStatement("UPDATE services SET is_active = true WHERE id = ?");
            ps.setInt(1, serviceId);
            int rows = ps.executeUpdate();
            if (rows == 0) { JsonUtil.notFound(resp); return; }
            JsonUtil.ok(resp, Map.of("serviceId", serviceId, "isActive", true));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private void updatePetTypes(HttpServletRequest req, HttpServletResponse resp, int serviceId) throws IOException {
        Map<String, Object> body = JsonUtil.readBody(req);
        Object petTypesObj = body.get("pet_types");

        if (!(petTypesObj instanceof List<?>)) {
            JsonUtil.badRequest(resp, "pet_types 必須為陣列"); return;
        }

        try (Connection conn = DatabasePool.getConnection()) {
            // Delete existing
            PreparedStatement del = conn.prepareStatement("DELETE FROM service_pet_types WHERE service_id = ?");
            del.setInt(1, serviceId);
            del.executeUpdate();

            // Insert new
            for (Object pt : (List<?>) petTypesObj) {
                PreparedStatement ins = conn.prepareStatement(
                    "INSERT INTO service_pet_types (service_id, pet_type) VALUES (?, ?)");
                ins.setInt(1, serviceId);
                ins.setString(2, pt.toString());
                ins.executeUpdate();
            }
            JsonUtil.ok(resp, Map.of("serviceId", serviceId, "message", "適用寵物類型更新成功"));
        } catch (SQLException e) {
            JsonUtil.error(resp, 500, e.getMessage());
        }
    }

    private Map<String, Object> serviceRowToMap(ResultSet rs) throws SQLException {
        Map<String, Object> m = new HashMap<>();
        m.put("id", rs.getInt("id"));
        m.put("serviceType", rs.getString("service_type"));
        m.put("name", rs.getString("name"));
        m.put("durationMin", rs.getInt("duration_min"));
        m.put("price", rs.getInt("price"));
        m.put("isActive", rs.getBoolean("is_active"));
        Array petTypesArr = rs.getArray("pet_types");
        if (petTypesArr != null) {
            Object[] ptArr = (Object[]) petTypesArr.getArray();
            List<String> ptList = new ArrayList<>();
            for (Object pt : ptArr) { if (pt != null) ptList.add(pt.toString()); }
            m.put("petTypes", ptList);
        } else {
            m.put("petTypes", List.of());
        }
        return m;
    }
}
