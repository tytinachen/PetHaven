package com.pethaven.util;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.TimeUnit;

/**
 * Feature: FR-AD-07 「待客戶確認」逾時自動接受
 *
 * Rule: 距預約服務時間 ≤ 24h 仍未回覆者，視同接受系統的改派 / 安排，
 *       status 自動推回「待服務」。
 *
 * Rule: 場館公休 / 無法自動改派的情形，逾時亦視同接受（保留客戶到場前要求改期或取消的權利由櫃檯處理）。
 *
 * 排程：每 5 分鐘掃一次。
 */
public class PendingConfirmationScheduler {
    private static final Logger log = LoggerFactory.getLogger(PendingConfirmationScheduler.class);
    private static final long ONE_DAY_MS = 24L * 60 * 60 * 1000;
    private static ScheduledExecutorService executor;

    public static void start() {
        if (executor != null) return;
        executor = Executors.newSingleThreadScheduledExecutor(r -> {
            Thread t = new Thread(r, "pending-confirmation-scheduler");
            t.setDaemon(true);
            return t;
        });
        executor.scheduleAtFixedRate(PendingConfirmationScheduler::tick, 30, 5 * 60, TimeUnit.SECONDS);
        log.info("PendingConfirmationScheduler started (every 5 min)");
    }

    public static void stop() {
        if (executor != null) {
            executor.shutdown();
            executor = null;
        }
    }

    private static void tick() {
        long now = System.currentTimeMillis();
        long threshold = now + ONE_DAY_MS; // 預約 service_at ≤ threshold 者要自動接受
        try (Connection conn = DatabasePool.getConnection()) {
            conn.setAutoCommit(false);
            try {
                // 找出 status=待客戶確認 且 (service_at OR check_in_at) <= threshold 者
                PreparedStatement sel = conn.prepareStatement(
                    "SELECT id FROM appointments WHERE status = '待客戶確認' " +
                    "AND COALESCE(service_at, check_in_at) IS NOT NULL " +
                    "AND COALESCE(service_at, check_in_at) <= ?");
                sel.setLong(1, threshold);
                ResultSet rs = sel.executeQuery();
                int count = 0;
                while (rs.next()) {
                    int apptId = rs.getInt(1);
                    PreparedStatement upd = conn.prepareStatement(
                        "UPDATE appointments SET status = '待服務', pending_since = NULL, updated_at = ? WHERE id = ?");
                    upd.setLong(1, now);
                    upd.setInt(2, apptId);
                    upd.executeUpdate();

                    // 寫 audit_log，operator_user_id 用 0 代表系統；若 schema 不允許 0，改為原 created_by
                    PreparedStatement creatorPs = conn.prepareStatement(
                        "SELECT created_by FROM appointments WHERE id = ?");
                    creatorPs.setInt(1, apptId);
                    ResultSet crs = creatorPs.executeQuery();
                    int sysActor = crs.next() ? crs.getInt(1) : 1;

                    PreparedStatement audit = conn.prepareStatement(
                        "INSERT INTO audit_logs (operator_user_id, action_type, target_type, target_id, before_json, after_json, created_at) " +
                        "VALUES (?, '自動接受改派', 'appointments', ?, NULL, '{\"reason\":\"距服務時間 24h 內未回覆\"}', ?)");
                    audit.setInt(1, sysActor);
                    audit.setInt(2, apptId);
                    audit.setLong(3, now);
                    audit.executeUpdate();
                    count++;
                }
                conn.commit();
                if (count > 0) log.info("PendingConfirmationScheduler: auto-accepted {} appointments", count);
            } catch (Exception e) {
                conn.rollback();
                log.warn("PendingConfirmationScheduler tick failed", e);
            } finally {
                conn.setAutoCommit(true);
            }
        } catch (SQLException e) {
            log.warn("PendingConfirmationScheduler DB error", e);
        }
    }
}
