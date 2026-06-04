-- Pet Haven Database Schema
-- Based on spec/erm.dbml

DROP TABLE IF EXISTS audit_logs CASCADE;
DROP TABLE IF EXISTS reviews CASCADE;
DROP TABLE IF EXISTS consultations CASCADE;
DROP TABLE IF EXISTS payment_records CASCADE;
DROP TABLE IF EXISTS incident_reports CASCADE;
DROP TABLE IF EXISTS service_records CASCADE;
DROP TABLE IF EXISTS resource_locks CASCADE;
DROP TABLE IF EXISTS appointment_service_items CASCADE;
DROP TABLE IF EXISTS appointments CASCADE;
DROP TABLE IF EXISTS groomer_slots CASCADE;
DROP TABLE IF EXISTS groomer_services CASCADE;
DROP TABLE IF EXISTS lodging_rooms CASCADE;
DROP TABLE IF EXISTS service_pet_types CASCADE;
DROP TABLE IF EXISTS services CASCADE;
DROP TABLE IF EXISTS pet_special_needs CASCADE;
DROP TABLE IF EXISTS pets CASCADE;
DROP TABLE IF EXISTS users CASCADE;

-- users table
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    account VARCHAR(100) UNIQUE,
    password_hash VARCHAR(255),
    phone VARCHAR(20) NOT NULL UNIQUE,
    role VARCHAR(50) NOT NULL CHECK (role IN ('Member', 'Front Desk', 'Groomer', 'Administrator')),
    account_status VARCHAR(20) NOT NULL CHECK (account_status IN ('啟用', '停用', '未啟用')),
    is_first_login BOOLEAN NOT NULL DEFAULT FALSE,
    initial_password_hash VARCHAR(255),
    password_reset_unlocked BOOLEAN NOT NULL DEFAULT FALSE,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL,
    CONSTRAINT account_alphanumeric CHECK (account IS NULL OR account ~ '^[a-zA-Z0-9]{4,20}$')
);

-- pets table
CREATE TABLE pets (
    id SERIAL PRIMARY KEY,
    owner_user_id INT NOT NULL REFERENCES users(id),
    name VARCHAR(255) NOT NULL,
    pet_type VARCHAR(20) NOT NULL CHECK (pet_type IN ('貓', '狗', '倉鼠', '天竺鼠', '兔子')),
    breed VARCHAR(255),
    age INT CHECK (age IS NULL OR age > 0),
    vaccine_info TEXT,
    photo_url VARCHAR(500),
    has_special_needs BOOLEAN NOT NULL DEFAULT FALSE,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL
);

-- pet_special_needs table (one-to-one with pets)
CREATE TABLE pet_special_needs (
    id SERIAL PRIMARY KEY,
    pet_id INT NOT NULL UNIQUE REFERENCES pets(id) ON DELETE CASCADE,
    diet_notes TEXT,
    medication_name VARCHAR(255),
    medication_dose VARCHAR(255),
    medication_frequency VARCHAR(255),
    behavior_notes TEXT,
    can_group_housing BOOLEAN,
    env_temp_pref VARCHAR(100),
    env_humidity_pref VARCHAR(100),
    env_enrichment_notes TEXT
);

-- services table
CREATE TABLE services (
    id SERIAL PRIMARY KEY,
    service_type VARCHAR(20) NOT NULL CHECK (service_type IN ('旅宿', '美容')),
    name VARCHAR(255) NOT NULL,
    duration_min INT NOT NULL,
    price INT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE
);

-- service_pet_types join table
CREATE TABLE service_pet_types (
    id SERIAL PRIMARY KEY,
    service_id INT NOT NULL REFERENCES services(id) ON DELETE CASCADE,
    pet_type VARCHAR(20) NOT NULL CHECK (pet_type IN ('貓', '狗', '倉鼠', '天竺鼠', '兔子')),
    UNIQUE (service_id, pet_type)
);

-- lodging_rooms table
CREATE TABLE lodging_rooms (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    pet_type_scope VARCHAR(20) NOT NULL CHECK (pet_type_scope IN ('貓', '狗', '倉鼠', '天竺鼠', '兔子')),
    capacity INT NOT NULL CHECK (capacity >= 1),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    env_notes TEXT
);

-- groomer_services table
CREATE TABLE groomer_services (
    id SERIAL PRIMARY KEY,
    groomer_user_id INT NOT NULL REFERENCES users(id),
    service_id INT NOT NULL REFERENCES services(id),
    UNIQUE (groomer_user_id, service_id)
);

-- groomer_slots table
CREATE TABLE groomer_slots (
    id SERIAL PRIMARY KEY,
    groomer_user_id INT NOT NULL REFERENCES users(id),
    weekday INT NOT NULL CHECK (weekday BETWEEN 0 AND 6),
    slot_start VARCHAR(10) NOT NULL,
    slot_end VARCHAR(10) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE
);

-- appointments table
-- 「待客戶確認」：因資源異動（FR-AD-07）而被打斷的預約，等客戶確認接受改派 / 改期 / 取消
CREATE TABLE appointments (
    id SERIAL PRIMARY KEY,
    appointment_no VARCHAR(50) NOT NULL UNIQUE,
    member_user_id INT NOT NULL REFERENCES users(id),
    pet_id INT NOT NULL REFERENCES pets(id),
    booking_type VARCHAR(20) NOT NULL CHECK (booking_type IN ('旅宿', '美容', '旅宿+美容')),
    status VARCHAR(30) NOT NULL CHECK (status IN ('待服務', '待客戶確認', '服務完成_待交付', '已完成', '已取消')),
    payment_status VARCHAR(20) NOT NULL CHECK (payment_status IN ('待付款', '已付款', '已退款')),
    estimated_fee INT,
    check_in_at BIGINT,
    check_out_at BIGINT,
    service_at BIGINT,
    notes TEXT,
    -- 待客戶確認相關
    confirm_required_reason TEXT,
    -- 自動改派的「前後對照」snapshot（JSON），格式：{"closure_id":N,"changes":[{"item_id":X,"old":...,"new":...}],"auto_reassigned":true|false}
    reassignment_snapshot TEXT,
    triggered_by_closure_id INT,  -- FK 在 resource_closures 建立後補加
    pending_since BIGINT,
    created_by INT NOT NULL REFERENCES users(id),
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL
);

-- appointment_service_items table
CREATE TABLE appointment_service_items (
    id SERIAL PRIMARY KEY,
    appointment_id INT NOT NULL REFERENCES appointments(id) ON DELETE CASCADE,
    service_id INT NOT NULL REFERENCES services(id),
    assigned_groomer_id INT REFERENCES users(id),
    start_at BIGINT,
    end_at BIGINT,
    item_status VARCHAR(20) NOT NULL CHECK (item_status IN ('待服務', '進行中', '已完成', '已取消'))
);

-- resource_locks table
CREATE TABLE resource_locks (
    id SERIAL PRIMARY KEY,
    lock_type VARCHAR(50) NOT NULL,
    resource_id INT NOT NULL,
    appointment_id INT NOT NULL REFERENCES appointments(id),
    start_at BIGINT NOT NULL,
    end_at BIGINT NOT NULL,
    created_at BIGINT NOT NULL,
    deleted_at BIGINT
);

-- service_records table
CREATE TABLE service_records (
    id SERIAL PRIMARY KEY,
    appointment_id INT NOT NULL REFERENCES appointments(id),
    groomer_user_id INT NOT NULL REFERENCES users(id),
    record_type VARCHAR(30) NOT NULL CHECK (record_type IN ('飲食活動環境', '健康觀察', '美容服務項目', '美容前後照', '一般備註')),
    content_json TEXT,
    before_photo_urls TEXT,
    after_photo_urls TEXT,
    completed_at BIGINT
);

-- incident_reports table
CREATE TABLE incident_reports (
    id SERIAL PRIMARY KEY,
    appointment_id INT NOT NULL REFERENCES appointments(id),
    groomer_user_id INT NOT NULL REFERENCES users(id),
    severity VARCHAR(10) NOT NULL CHECK (severity IN ('輕微', '中度', '嚴重')),
    content TEXT NOT NULL,
    acknowledged_by_front_desk BOOLEAN NOT NULL DEFAULT FALSE,
    created_at BIGINT NOT NULL
);

-- payment_records table
CREATE TABLE payment_records (
    id SERIAL PRIMARY KEY,
    appointment_id INT NOT NULL REFERENCES appointments(id),
    type VARCHAR(20) NOT NULL CHECK (type IN ('payment', 'refund')),
    amount INT NOT NULL CHECK (amount > 0),
    method VARCHAR(50) NOT NULL,
    paid_at BIGINT NOT NULL,
    operator_user_id INT NOT NULL REFERENCES users(id),
    -- refund_scope: 僅 type='refund' 時有值，'full' = 整筆退款、'partial' = 部分項目退款
    refund_scope VARCHAR(20) CHECK (refund_scope IS NULL OR refund_scope IN ('full', 'partial'))
);

-- consultations table
CREATE TABLE consultations (
    id SERIAL PRIMARY KEY,
    member_user_id INT NOT NULL REFERENCES users(id),
    content TEXT NOT NULL,
    status VARCHAR(20) NOT NULL CHECK (status IN ('未回覆', '已回覆')),
    replied_by INT REFERENCES users(id),
    replied_content TEXT,
    replied_at BIGINT,
    created_at BIGINT NOT NULL
);

-- reviews table (one-to-one with appointments)
CREATE TABLE reviews (
    id SERIAL PRIMARY KEY,
    appointment_id INT NOT NULL UNIQUE REFERENCES appointments(id),
    member_user_id INT NOT NULL REFERENCES users(id),
    rating INT NOT NULL CHECK (rating BETWEEN 1 AND 5),
    content TEXT,
    photo_urls TEXT,
    created_at BIGINT NOT NULL
);

-- audit_logs table
CREATE TABLE audit_logs (
    id SERIAL PRIMARY KEY,
    operator_user_id INT NOT NULL REFERENCES users(id),
    action_type VARCHAR(50) NOT NULL CHECK (action_type IN ('建立預約', '修改預約', '取消預約', '付款', '退款', '停用帳號', '角色異動', '建立資源異動', '解除資源異動', '修改資源異動', '自動改派', '客戶接受改派', '客戶取消改派', '自動接受改派')),
    target_type VARCHAR(100) NOT NULL,
    target_id INT NOT NULL,
    before_json TEXT,
    after_json TEXT,
    created_at BIGINT NOT NULL
);

-- resource_closures table
-- Feature: FR-AD-07 服務資源規則臨時異動（場館公休 / 房間維修 / 美容師請假）
-- target_kind='all'：整館公休；其餘指向 lodging_rooms.id 或 users.id
CREATE TABLE resource_closures (
    id SERIAL PRIMARY KEY,
    closure_type VARCHAR(20) NOT NULL CHECK (closure_type IN ('場館公休', '房間維修', '美容師請假')),
    target_kind VARCHAR(20) NOT NULL CHECK (target_kind IN ('all', 'lodging_room', 'groomer')),
    target_id INT,
    start_at BIGINT NOT NULL,
    end_at BIGINT NOT NULL,
    reason TEXT,
    created_by INT NOT NULL REFERENCES users(id),
    created_at BIGINT NOT NULL,
    cancelled_at BIGINT,
    cancelled_by INT REFERENCES users(id),
    CHECK (end_at > start_at),
    CHECK ((target_kind = 'all' AND target_id IS NULL)
        OR (target_kind <> 'all' AND target_id IS NOT NULL))
);

-- 補加 appointments.triggered_by_closure_id 的外鍵
ALTER TABLE appointments
    ADD CONSTRAINT fk_appointments_triggered_closure
    FOREIGN KEY (triggered_by_closure_id) REFERENCES resource_closures(id);

-- Performance indexes
-- resource_locks: 時段衝突查詢的核心，無索引會全表掃描
CREATE INDEX idx_resource_locks_type_resource ON resource_locks(lock_type, resource_id);
CREATE INDEX idx_resource_locks_time ON resource_locks(start_at, end_at) WHERE deleted_at IS NULL;

-- appointments: 依會員、狀態查詢
CREATE INDEX idx_appointments_member ON appointments(member_user_id);
CREATE INDEX idx_appointments_status ON appointments(status);
CREATE INDEX idx_appointments_check_in ON appointments(check_in_at) WHERE check_in_at IS NOT NULL;

-- appointment_service_items: 依預約查詢服務項目
CREATE INDEX idx_appointment_items_appt ON appointment_service_items(appointment_id);

-- groomer_slots: 依美容師查詢排班
CREATE INDEX idx_groomer_slots_groomer ON groomer_slots(groomer_user_id, weekday);

-- resource_closures: 建立預約時做時段交集查詢
CREATE INDEX idx_closures_target ON resource_closures(target_kind, target_id, start_at, end_at) WHERE cancelled_at IS NULL;

-- pets: 依飼主查詢
CREATE INDEX idx_pets_owner ON pets(owner_user_id);

-- audit_logs: 依操作者、時間查詢
CREATE INDEX idx_audit_logs_operator ON audit_logs(operator_user_id);
CREATE INDEX idx_audit_logs_created ON audit_logs(created_at);
