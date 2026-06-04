-- Pet Haven Seed Data
-- Run schema.sql first, then this file

-- ============================================================
-- USERS
-- Roles: Member, Front Desk, Groomer, Administrator
-- password_hash for 'Pass1234' using BCrypt (pre-hashed)
-- ============================================================

INSERT INTO users (name, account, password_hash, phone, role, account_status, is_first_login, initial_password_hash, password_reset_unlocked, created_at, updated_at) VALUES
-- Administrators
('系統管理員', 'admin01', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0900000001', 'Administrator', '啟用', false, null, false, 1700000000000, 1700000000000),

-- Front Desk
('周薇安', 'frontdesk01', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0900000002', 'Front Desk', '啟用', false, null, false, 1700000000000, 1700000000000),
('何宛庭', 'frontdesk02', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0900000003', 'Front Desk', '啟用', false, null, false, 1700000000000, 1700000000000),

-- Groomers
('Vivian', 'groomer01', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0900000004', 'Groomer', '啟用', false, null, false, 1700000000000, 1700000000000),
('Ariel', 'groomer02', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0900000005', 'Groomer', '啟用', false, null, false, 1700000000000, 1700000000000),
('新員工', 'newstaff01', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0900000010', 'Groomer', '啟用', true, '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', false, 1700000000000, 1700000000000),
-- Disabled staff
('停用美容師', 'disabled01', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0900000011', 'Groomer', '停用', false, null, false, 1700000000000, 1700000000000),
-- Staff for role change
('Momo', 'staff01', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0900000012', 'Groomer', '啟用', false, null, false, 1700000000000, 1700000000000),

-- Members
('陳育婷', 'member01', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0912345678', 'Member', '啟用', false, null, false, 1700000000000, 1700000000000),
('林文哲', 'member02', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0922345678', 'Member', '啟用', false, null, true, 1700000000000, 1700000000000),
('黃宥銘', 'member03', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0933345678', 'Member', '啟用', false, null, false, 1700000000000, 1700000000000),
('蘇怡君', 'member04', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0944345678', 'Member', '啟用', false, null, false, 1700000000000, 1700000000000),
('趙詠淇', 'member05', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0955345678', 'Member', '啟用', false, null, false, 1700000000000, 1700000000000),
-- First-login member (for onboarding pet prompt test)
('吳承翰', 'newmember01', '$2a$10$FZpluy.EH4T.n0vcMRMR..2yHNepMfo.YUPmLjlJQKZjO9OiaBDge', '0977001001', 'Member', '啟用', true, null, false, 1700000000000, 1700000000000),
-- Member created by front desk (no account/password)
('鄭家寧', null, null, '0933111222', 'Member', '啟用', false, null, false, 1700000000000, 1700000000000);

-- ============================================================
-- SERVICES
-- 美容時長與定價參考：
--   PetPark：小型犬小美容 $500/2h、大美容 $1000/3h；貓 $800~2000/2~4h
--   浴毛屋：自助水療機 + SPA + 暖烘平台（主打深層清潔）
--   Lucky兔子旅館：兔/貓/天竺鼠住宿，長期優惠
--   Cavyard：天竺鼠旅宿 簡約班$250/晚(1隻)、溫馨班$300起(1-2隻)、歡樂班$500起(2-5隻)
-- ============================================================

-- service_id 1–11
INSERT INTO services (service_type, name, duration_min, price, is_active) VALUES
-- 美容：犬貓
('美容', '基礎洗澡',   60,   800, true),   -- id=1  小型犬貓，含吹整；參考浴毛屋 SPA機 + PetPark $500起
('美容', '洗澡剪毛',   90,  1200, true),   -- id=2  小美容，洗+吹+局部修剪；PetPark 小型 $1000起
('美容', '全套美容',  120,  1800, true),   -- id=3  大美容，全身修剪造型；PetPark 小型 $1600起
('美容', '染色造型',  150,  2200, true),   -- id=4  造型染色，時間含洗吹
-- 美容：小動物
('美容', '指甲修剪',   20,   150, true),   -- id=5  全物種，20min；PetPark $100起
('美容', '耳道清潔',   20,   150, true),   -- id=6  犬貓兔，20min；PetPark $100起
('美容', '小動物梳毛護理', 30, 280, true), -- id=7  天竺鼠/兔子，含指甲+梳毛；Lucky兔子旅館專業美容
-- 旅宿：犬貓（按晚計費，duration=1440 代表一晚24h）
('旅宿', '標準旅宿',  1440,  600, true),   -- id=8  犬貓標準房；
('旅宿', '豪華旅宿',  1440,  900, true),   -- id=9  犬貓獨立套房
-- 旅宿：小動物（按晚，依豬寶窩窩/Lucky定價）
('旅宿', '天竺鼠旅宿', 1440, 250, true),  -- id=10 Cavyard 簡約班 $250/晚(1隻)；多隻另議
('旅宿', '兔子旅宿',  1440,  400, true);  -- id=11 Lucky兔子旅館定價，長住優惠另議

-- service_pet_types
INSERT INTO service_pet_types (service_id, pet_type) VALUES
-- id=1 基礎洗澡
(1, '貓'), (1, '狗'),
-- id=2 洗澡剪毛
(2, '貓'), (2, '狗'),
-- id=3 全套美容
(3, '貓'), (3, '狗'),
-- id=4 染色造型（僅犬）
(4, '狗'),
-- id=5 指甲修剪（全物種）
(5, '貓'), (5, '狗'), (5, '倉鼠'), (5, '天竺鼠'), (5, '兔子'),
-- id=6 耳道清潔
(6, '貓'), (6, '狗'), (6, '兔子'),
-- id=7 小動物梳毛護理
(7, '天竺鼠'), (7, '兔子'),
-- id=8 標準旅宿（犬貓）
(8, '貓'), (8, '狗'),
-- id=9 豪華旅宿（犬貓）
(9, '貓'), (9, '狗'),
-- id=10 天竺鼠旅宿
(10, '天竺鼠'), (10, '倉鼠'),
-- id=11 兔子旅宿
(11, '兔子');

-- ============================================================
-- LODGING ROOMS
-- ============================================================

INSERT INTO lodging_rooms (name, pet_type_scope, capacity, is_active, env_notes) VALUES
-- 貓咪獨立套房（豪華）
('貓房A-1', '貓', 1, true, '溫度22-26°C，濕度45-60%，含攀爬架與貓抓板'),
('貓房A-2', '貓', 1, true, '溫度22-26°C，濕度45-60%，含攀爬架與貓抓板'),
('貓房A-3', '貓', 2, true, '溫度22-26°C，適合同家庭多貓同住'),
-- 狗狗住宿房（標準/豪華）
('狗房B-1', '狗', 1, true, '溫度20-25°C，適合小中型犬'),
('狗房B-2', '狗', 1, true, '溫度20-25°C，適合小中型犬'),
('狗房B-3', '狗', 1, true, '溫度20-25°C，大型犬專用加大空間'),
-- 小動物照護區（溫控恆定）
('小動物室C-1', '倉鼠', 4, true, '溫度18-22°C，濕度40-50%，提供跑輪與躲避屋'),
('天竺鼠室C-2', '天竺鼠', 3, true, '溫度18-24°C，濕度40-55%，寬敞活動空間'),
('兔子室C-3', '兔子', 2, true, '溫度18-22°C，濕度40-55%，獨立隔間防止互搶地盤'),
-- 停用（設備維修）
('停用貓房D-1', '貓', 1, false, null);

-- ============================================================
-- GROOMER SERVICES
-- 服務 ID 對照：
--   1=基礎洗澡  2=洗澡剪毛  3=全套美容  4=染色造型
--   5=指甲修剪  6=耳道清潔  7=小動物梳毛護理
-- ============================================================

INSERT INTO groomer_services (groomer_user_id, service_id) VALUES
-- groomer01 Vivian (id=4)：犬貓全套，含洗澡/剪毛/全套/指甲/耳道
(4, 1), (4, 2), (4, 3), (4, 5), (4, 6),
-- groomer02 Ariel (id=5)：洗澡/染色造型/耳道/小動物梳毛
(5, 1), (5, 2), (5, 4), (5, 6), (5, 7),
-- staff01 Momo (id=8)：基礎洗澡 + 指甲修剪 + 小動物梳毛護理
(8, 1), (8, 5), (8, 7);

-- ============================================================
-- GROOMER SLOTS
-- 參考實際寵物美容店開放時段（09:00–18:00，午休 12:00–13:00）
-- ============================================================

INSERT INTO groomer_slots (groomer_user_id, weekday, slot_start, slot_end, is_active) VALUES
-- groomer01 Vivian：週一至週五 09:00-12:00 / 13:00-18:00
(4, 1, '09:00', '12:00', true),
(4, 1, '13:00', '18:00', true),
(4, 2, '09:00', '12:00', true),
(4, 2, '13:00', '18:00', true),
(4, 3, '09:00', '12:00', true),
(4, 3, '13:00', '18:00', true),
(4, 4, '09:00', '12:00', true),
(4, 4, '13:00', '18:00', true),
(4, 5, '09:00', '12:00', true),
(4, 5, '13:00', '18:00', true),
-- groomer02 Ariel：週三至週日 10:00-13:00 / 14:00-19:00
(5, 3, '10:00', '13:00', true),
(5, 3, '14:00', '19:00', true),
(5, 4, '10:00', '13:00', true),
(5, 4, '14:00', '19:00', true),
(5, 5, '10:00', '13:00', true),
(5, 5, '14:00', '19:00', true),
(5, 6, '10:00', '13:00', true),
(5, 6, '14:00', '19:00', true),
(5, 0, '10:00', '13:00', true),
(5, 0, '14:00', '19:00', true),
-- staff01 Momo (小動物專員)：週二、四、六 09:00-12:00 / 13:00-17:00
(8, 2, '09:00', '12:00', true),
(8, 2, '13:00', '17:00', true),
(8, 4, '09:00', '12:00', true),
(8, 4, '13:00', '17:00', true),
(8, 6, '09:00', '12:00', true),
(8, 6, '13:00', '17:00', true);

-- ============================================================
-- PETS
-- ============================================================

INSERT INTO pets (owner_user_id, name, pet_type, breed, age, vaccine_info, photo_url, has_special_needs, created_at, updated_at) VALUES
-- member01's pets (id=9)
(9, 'Mochi', '貓', '波斯貓', 3, '已完成三合一疫苗', null, false, 1700000000000, 1700000000000),
(9, 'Cooper', '狗', '拉布拉多', 5, '已完成五合一疫苗', null, true, 1700000000000, 1700000000000),
-- member02's pets (id=10)
(10, 'Luna', '貓', '英國短毛貓', 2, null, null, false, 1700000000000, 1700000000000),
(10, 'Oreo', '狗', '貴賓狗', 4, '已完成疫苗接種', null, false, 1700000000000, 1700000000000),
-- member03's pets (id=11)
(11, 'Peanut', '倉鼠', null, 1, null, null, true, 1700000000000, 1700000000000),
(11, 'Hazel', '兔子', '荷蘭侏儒兔', 2, null, null, false, 1700000000000, 1700000000000),
-- member04's pets (id=12)
(12, 'Buddy', '狗', '柴犬', 3, '已完成疫苗', null, false, 1700000000000, 1700000000000),
-- member05's pets (id=13)
(13, 'Mango', '貓', '暹羅貓', 6, null, null, false, 1700000000000, 1700000000000),
(13, 'Biscuit', '天竺鼠', null, 1, null, null, false, 1700000000000, 1700000000000);

-- ============================================================
-- PET SPECIAL NEEDS
-- ============================================================

INSERT INTO pet_special_needs (pet_id, diet_notes, medication_name, medication_dose, medication_frequency, behavior_notes, can_group_housing, env_temp_pref, env_humidity_pref, env_enrichment_notes) VALUES
-- Cooper (pet id=2): special needs
(2, '低鹽低脂飼料', '心臟藥', '0.5顆', '每日一次', '怕陌生人，易吠叫', false, null, null, null),
-- Peanut (pet id=5): hamster special needs
(5, '無糖乾糧', null, null, null, '夜行性，白天睡覺', false, '22-25°C', '50-60%', '需要跑輪');

-- ============================================================
-- APPOINTMENTS
-- ============================================================

INSERT INTO appointments (appointment_no, member_user_id, pet_id, booking_type, status, payment_status, estimated_fee, check_in_at, check_out_at, service_at, notes, created_by, created_at, updated_at) VALUES
-- 待服務 appointments
-- APT-001: Mochi(貓) 洗澡剪毛 $1200
('APT-2026-001', 9, 1, '美容', '待服務', '待付款', 1200, null, null, 1746878400000, '請輕柔對待，貓咪容易緊張', 9, 1700000000000, 1700000000000),
-- APT-002: Cooper(狗) 標準旅宿 3天 $600×3=$1800
('APT-2026-002', 9, 2, '旅宿', '待服務', '待付款', 1800, 1746864000000, 1747123200000, null, '需低鹽低脂飼料，每日一次心臟藥 0.5 顆', 9, 1700000000000, 1700000000000),
-- APT-003: Luna(貓) 基礎洗澡 $800
('APT-2026-003', 10, 3, '美容', '待服務', '待付款', 800, null, null, 1746936000000, null, 10, 1700000000000, 1700000000000),
-- APT-004: Oreo(狗貴賓) 旅宿+美容，旅宿5天 $600×5=$3000，洗澡剪毛 $1200，合計 $4200
('APT-2026-004', 10, 4, '旅宿+美容', '待服務', '待付款', 4200, 1746864000000, 1747296000000, 1747036800000, null, 10, 1700000000000, 1700000000000),
-- APT-005: Peanut(倉鼠) 小動物旅宿 1晚 $250（倉鼠用天竺鼠旅宿id=10）
('APT-2026-005', 11, 5, '旅宿', '待服務', '待付款', 250, 1746864000000, 1746950400000, null, '夜行性，白天勿打擾；需保持溫度22-25°C', 11, 1700000000000, 1700000000000),
-- 服務完成_待交付
-- APT-006: Buddy(柴犬) 全套美容 $1800
('APT-2026-006', 12, 7, '美容', '服務完成_待交付', '待付款', 1800, null, null, 1746777600000, null, 12, 1700000000000, 1700000000000),
-- APT-007: Mango(暹羅貓) 標準旅宿 2晚 $600×2=$1200
('APT-2026-007', 13, 8, '旅宿', '服務完成_待交付', '待付款', 1200, 1746691200000, 1746864000000, null, null, 13, 1700000000000, 1700000000000),
-- 已完成
-- APT-008: Mochi(貓) 洗澡剪毛（已付款）$1200
('APT-2026-008', 9, 1, '美容', '已完成', '已付款', 1200, null, null, 1746086400000, null, 9, 1700000000000, 1700000000000),
-- APT-009: Luna(貓) 標準旅宿 2晚 $600×2=$1200（已付款）
('APT-2026-009', 10, 3, '旅宿', '已完成', '已付款', 1200, 1745654400000, 1745827200000, null, null, 10, 1700000000000, 1700000000000),
-- APT-010: Buddy(柴犬) 基礎洗澡（已退款）$800
('APT-2026-010', 12, 7, '美容', '已完成', '已退款', 800, null, null, 1745827200000, null, 12, 1700000000000, 1700000000000),
-- 已取消
-- APT-011: Mango(暹羅貓) 洗澡剪毛（已取消）
('APT-2026-011', 13, 8, '美容', '已取消', '待付款', 1200, null, null, 1746864000000, null, 13, 1700000000000, 1700000000000),
-- APT-012: Hazel(荷蘭侏儒兔) 兔子旅宿 2晚 $400×2=$800（待交付，有異常）
('APT-2026-012', 11, 6, '旅宿', '服務完成_待交付', '待付款', 800, 1746691200000, 1746864000000, null, null, 11, 1700000000000, 1700000000000),
-- 已完成（搭配下方 reviews 補 5 筆顧客評價）
-- APT-013: Oreo(貴賓狗) 基礎洗澡 $800
('APT-2026-013', 10, 4, '美容', '已完成', '已付款',  800, null, null, 1744682400000, null, 10, 1700000000000, 1700000000000),
-- APT-014: Buddy(柴犬) 洗澡剪毛 $1200
('APT-2026-014', 12, 7, '美容', '已完成', '已付款', 1200, null, null, 1744956000000, null, 12, 1700000000000, 1700000000000),
-- APT-015: Biscuit(天竺鼠) 天竺鼠旅宿 1晚 $250
('APT-2026-015', 13, 9, '旅宿', '已完成', '已付款',  250, 1745132400000, 1745204400000, null, null, 13, 1700000000000, 1700000000000),
-- APT-016: Hazel(兔子) 小動物梳毛護理 $280
('APT-2026-016', 11, 6, '美容', '已完成', '已付款',  280, null, null, 1745290800000, null, 11, 1700000000000, 1700000000000),
-- APT-017: Cooper(拉布拉多) 全套美容 $1800
('APT-2026-017',  9, 2, '美容', '已完成', '已付款', 1800, null, null, 1745560800000, null,  9, 1700000000000, 1700000000000);

-- ============================================================
-- APPOINTMENT SERVICE ITEMS
-- ============================================================

-- service_id 對照：1=基礎洗澡(60m) 2=洗澡剪毛(90m) 3=全套美容(120m) 4=染色造型(150m)
--   5=指甲修剪(20m) 6=耳道清潔(20m) 7=小動物梳毛(30m)
--   8=標準旅宿(1440m) 9=豪華旅宿(1440m) 10=天竺鼠旅宿(1440m) 11=兔子旅宿(1440m)
INSERT INTO appointment_service_items (appointment_id, service_id, assigned_groomer_id, start_at, end_at, item_status) VALUES
-- APT-2026-001 Mochi(貓) 洗澡剪毛 90min，groomer01
(1, 2, 4, 1746878400000, 1746883800000, '待服務'),
-- APT-2026-002 Cooper(狗) 標準旅宿
(2, 8, null, 1746864000000, 1747123200000, '待服務'),
-- APT-2026-003 Luna(貓) 基礎洗澡 60min，groomer01
(3, 1, 4, 1746936000000, 1746939600000, '待服務'),
-- APT-2026-004 Oreo(狗) 旅宿+美容
(4, 8, null, 1746864000000, 1747296000000, '待服務'),
(4, 2, 5, 1747036800000, 1747042200000, '待服務'),
-- APT-2026-005 Peanut(倉鼠) 天竺鼠旅宿（倉鼠使用同一房型）
(5, 10, null, 1746864000000, 1746950400000, '待服務'),
-- APT-2026-006 Buddy(柴犬) 全套美容 120min，groomer01
(6, 3, 4, 1746777600000, 1746784800000, '已完成'),
-- APT-2026-007 Mango(暹羅貓) 標準旅宿
(7, 8, null, 1746691200000, 1746864000000, '已完成'),
-- APT-2026-008 Mochi(貓) 洗澡剪毛 90min（已完成）
(8, 2, 4, 1746086400000, 1746091800000, '已完成'),
-- APT-2026-009 Luna(貓) 標準旅宿（已完成）
(9, 8, null, 1745654400000, 1745827200000, '已完成'),
-- APT-2026-010 Buddy(柴犬) 基礎洗澡 60min（已完成）groomer02
(10, 1, 5, 1745827200000, 1745830800000, '已完成'),
-- APT-2026-011 Mango(暹羅貓) 洗澡剪毛（已取消）
(11, 2, 4, 1746864000000, 1746869400000, '已取消'),
-- APT-2026-012 Hazel(兔子) 兔子旅宿（有異常事故）
(12, 11, null, 1746691200000, 1746864000000, '已完成'),
-- APT-2026-013 Oreo(狗) 基礎洗澡 60min，Vivian
(13, 1, 4, 1744682400000, 1744686000000, '已完成'),
-- APT-2026-014 Buddy(柴犬) 洗澡剪毛 90min，Ariel
(14, 2, 5, 1744956000000, 1744961400000, '已完成'),
-- APT-2026-015 Biscuit(天竺鼠) 天竺鼠旅宿
(15, 10, null, 1745132400000, 1745204400000, '已完成'),
-- APT-2026-016 Hazel(兔子) 小動物梳毛護理 30min，Momo
(16, 7, 8, 1745290800000, 1745292600000, '已完成'),
-- APT-2026-017 Cooper(拉布拉多) 全套美容 120min，Vivian
(17, 3, 4, 1745560800000, 1745568000000, '已完成');

-- ============================================================
-- RESOURCE LOCKS
-- ============================================================

-- 住宿房間 ID：貓A-1=1, 貓A-2=2, 貓A-3=3, 狗B-1=4, 狗B-2=5, 狗B-3=6
--   小動物C-1=7(倉鼠), 天竺鼠C-2=8, 兔子C-3=9
INSERT INTO resource_locks (lock_type, resource_id, appointment_id, start_at, end_at, created_at, deleted_at) VALUES
-- APT-2026-001: groomer01 Vivian 鎖定
('groomer', 4, 1, 1746878400000, 1746883800000, 1700000000000, null),
-- APT-2026-002: Cooper(狗) 狗房B-1=4
('room', 4, 2, 1746864000000, 1747123200000, 1700000000000, null),
-- APT-2026-003: groomer01 鎖定
('groomer', 4, 3, 1746936000000, 1746939600000, 1700000000000, null),
-- APT-2026-004: Oreo(狗) 狗房B-2=5 + groomer02 Ariel
('room', 5, 4, 1746864000000, 1747296000000, 1700000000000, null),
('groomer', 5, 4, 1747036800000, 1747042200000, 1700000000000, null),
-- APT-2026-005: Peanut(倉鼠) 小動物室C-1=7
('room', 7, 5, 1746864000000, 1746950400000, 1700000000000, null),
-- APT-2026-007: Mango(暹羅貓) 貓房A-1=1
('room', 1, 7, 1746691200000, 1746864000000, 1700000000000, null),
-- APT-2026-009: Luna(貓) 貓房A-2=2（已完成）
('room', 2, 9, 1745654400000, 1745827200000, 1700000000000, null),
-- APT-2026-011: 已取消（soft deleted）
('groomer', 4, 11, 1746864000000, 1746869400000, 1700000000000, 1700100000000),
-- APT-2026-012: Hazel(兔子) 兔子室C-3=9
('room', 9, 12, 1746691200000, 1746864000000, 1700000000000, null),
-- APT-2026-013: Vivian 美容鎖定
('groomer', 4, 13, 1744682400000, 1744686000000, 1700000000000, null),
-- APT-2026-014: Ariel 美容鎖定
('groomer', 5, 14, 1744956000000, 1744961400000, 1700000000000, null),
-- APT-2026-015: Biscuit(天竺鼠) 天竺鼠C-2=8
('room', 8, 15, 1745132400000, 1745204400000, 1700000000000, null),
-- APT-2026-016: Momo 美容鎖定
('groomer', 8, 16, 1745290800000, 1745292600000, 1700000000000, null),
-- APT-2026-017: Vivian 美容鎖定
('groomer', 4, 17, 1745560800000, 1745568000000, 1700000000000, null);

-- ============================================================
-- SERVICE RECORDS
-- ============================================================

INSERT INTO service_records (appointment_id, groomer_user_id, record_type, content_json, before_photo_urls, after_photo_urls, completed_at) VALUES
-- APT-2026-006 (美容, 服務完成_待交付)
(6, 4, '美容服務項目', '{"items":["洗澡","剪毛","指甲修剪"]}', null, null, 1746784800000),
(6, 4, '美容前後照', null, '/photos/before_appt6.jpg', '/photos/after_appt6.jpg', 1746784800000),
-- APT-2026-008 (已完成)
(8, 4, '美容服務項目', '{"items":["洗澡","剪毛"]}', null, null, 1746091800000),
(8, 4, '一般備註', '{"note":"毛髮柔順，客戶非常滿意"}', null, null, 1746091800000),
-- APT-2026-009 (已完成, 旅宿)
(9, 4, '飲食活動環境', '{"diet":"正常進食兩次","activity":"活動量正常","environment":"溫度適宜"}', null, null, 1745827200000),
(9, 4, '健康觀察', '{"health":"狀況良好，無異常"}', null, null, 1745827200000);

-- ============================================================
-- INCIDENT REPORTS
-- ============================================================

INSERT INTO incident_reports (appointment_id, groomer_user_id, severity, content, acknowledged_by_front_desk, created_at) VALUES
-- APT-2026-012: unacknowledged incident (special needs not met)
(12, 4, '輕微', 'Hazel 在住宿期間對新環境有些緊張，進食量稍少，已適度安撫', false, 1746777600000),
-- APT-2026-005: acknowledged incident
(5, 4, '中度', 'Peanut 白天異常活躍，疑似環境不適，已調整溫度', true, 1746950400000),
-- APT-2026-010: old incident
(10, 5, '輕微', 'Buddy 對洗澡有輕微抗拒，已溫和處理', true, 1745830800000);

-- ============================================================
-- PAYMENT RECORDS
-- ============================================================

INSERT INTO payment_records (appointment_id, type, amount, method, paid_at, operator_user_id) VALUES
-- APT-2026-008 Mochi(貓) 洗澡剪毛 $1200（已付款）
(8, 'payment', 1200, '現金', 1746096000000, 2),
-- APT-2026-009 Luna(貓) 標準旅宿 2晚 $1200（已付款）
(9, 'payment', 1200, '信用卡', 1745830800000, 2),
-- APT-2026-010 Buddy(柴犬) 基礎洗澡 $800，收款後退款
(10, 'payment', 800, '現金', 1745834400000, 2),
(10, 'refund',  800, '現金', 1745920800000, 2),
-- APT-2026-013 Oreo 基礎洗澡 $800
(13, 'payment',  800, '現金',   1744689600000, 2),
-- APT-2026-014 Buddy 洗澡剪毛 $1200
(14, 'payment', 1200, '信用卡', 1744963200000, 3),
-- APT-2026-015 Biscuit 天竺鼠旅宿 $250
(15, 'payment',  250, '現金',   1745208000000, 2),
-- APT-2026-016 Hazel 小動物梳毛 $280
(16, 'payment',  280, '行動支付', 1745294400000, 3),
-- APT-2026-017 Cooper 全套美容 $1800
(17, 'payment', 1800, '信用卡', 1745571600000, 2);

-- ============================================================
-- CONSULTATIONS
-- ============================================================

INSERT INTO consultations (member_user_id, content, status, replied_by, replied_content, replied_at, created_at) VALUES
(9, '請問有提供貓咪全套美容服務嗎？收費如何？', '已回覆', 2, '您好！我們有提供全套美容服務，適用貓咪，收費 1800 元，需時約 2 小時，含全身修剪造型。', 1700086400000, 1700000000000),
(10, '我的狗狗明天可以臨時住宿嗎？', '未回覆', null, null, null, 1700100000000),
(11, '倉鼠可以寄宿嗎？需要帶什麼？', '未回覆', null, null, null, 1700200000000),
(12, '請問可以指定美容師嗎？', '已回覆', 3, '您好，可以的！預約時請在備註欄填寫希望指定的美容師姓名，我們會盡量安排。', 1700150000000, 1700120000000),
(13, '美容完成後可以看到照片嗎？', '未回覆', null, null, null, 1700300000000);

-- ============================================================
-- REVIEWS
-- ============================================================

INSERT INTO reviews (appointment_id, member_user_id, rating, content, photo_urls, created_at) VALUES
(8, 9, 5, 'Mochi 洗完澡後超香的！美容師很細心，下次還會來！', null, 1746100000000),
(9, 10, 4, 'Luna 住宿期間照顧很好，每天都有回報狀況，很放心。', null, 1745920000000),
-- 新增 5 筆顧客評價
(13, 10, 5, 'Oreo 第一次來，本來有點緊張，沒想到 Vivian 處理得超溫柔，洗完毛蓬蓬的還很香，完全沒看到牠不舒服的表情，會再回購！', null, 1744804800000),
(14, 12, 4, '剪毛造型剛剛好，Buddy 整個人精神都來了。唯一覺得可以更好的是想多看到一些過程照片，方便回家對照。整體還是很滿意，謝謝 Ariel！', null, 1745064000000),
(15, 13, 5, 'Biscuit 一晚住宿回來體態跟食慾都很正常，溫濕度紀錄都有跟我們同步，做為飼主真的很放心把孩子交給你們。', null, 1745294400000),
(16, 11, 3, 'Hazel 梳毛後乾淨很多，不過接送等待的時間比預期久了一點點。如果可以更精準預估完成時間就更好了，服務本身沒問題。', null, 1745377200000),
(17,  9, 5, 'Cooper 全套做完整個亮起來！Vivian 真的是專業，連耳朵、肛門腺都處理得乾乾淨淨，回家後活力滿滿。下次還是指定她！', null, 1745654400000);

-- ============================================================
-- AUDIT LOGS
-- ============================================================

INSERT INTO audit_logs (operator_user_id, action_type, target_type, target_id, before_json, after_json, created_at) VALUES
(9, '建立預約', 'appointments', 1, null, '{"appointment_no":"APT-2026-001","status":"待服務"}', 1700000000000),
(9, '建立預約', 'appointments', 2, null, '{"appointment_no":"APT-2026-002","status":"待服務"}', 1700000000000),
(10, '建立預約', 'appointments', 3, null, '{"appointment_no":"APT-2026-003","status":"待服務"}', 1700000000000),
(10, '建立預約', 'appointments', 4, null, '{"appointment_no":"APT-2026-004","status":"待服務"}', 1700000000000),
(11, '建立預約', 'appointments', 5, null, '{"appointment_no":"APT-2026-005","status":"待服務"}', 1700000000000),
(2, '付款', 'payment_records', 1, null, '{"amount":900,"type":"payment"}', 1746096000000),
(2, '付款', 'payment_records', 2, null, '{"amount":2000,"type":"payment"}', 1745830800000),
(2, '付款', 'payment_records', 3, null, '{"amount":600,"type":"payment"}', 1745834400000),
(2, '退款', 'payment_records', 4, null, '{"amount":600,"type":"refund"}', 1745920800000),
(13, '取消預約', 'appointments', 11, '{"status":"待服務"}', '{"status":"已取消"}', 1700000000000);

-- ============================================================
-- 序列校正（重要）
-- ============================================================
-- 上面的種子資料都帶明確 id 值插入；在 PostgreSQL，手動指定 SERIAL 欄位
-- 不會推進其底層序列，導致序列值落後於實際 MAX(id)。若不校正，第一次
-- 由程式新增資料時 nextval 會給出已被佔用的 id，觸發
--   duplicate key value violates unique constraint "<table>_pkey"
-- 以下自動把 public schema 內每個有序列的主鍵欄位推進到該表現有的 MAX(id)。
DO $$
DECLARE
    rec RECORD;
    max_id BIGINT;
BEGIN
    FOR rec IN
        SELECT c.relname AS table_name,
               a.attname AS column_name,
               pg_get_serial_sequence(quote_ident(c.relname), a.attname) AS seq
        FROM pg_class c
        JOIN pg_attribute a ON a.attrelid = c.oid
        WHERE c.relkind = 'r'
          AND c.relnamespace = 'public'::regnamespace
          AND pg_get_serial_sequence(quote_ident(c.relname), a.attname) IS NOT NULL
    LOOP
        EXECUTE format('SELECT COALESCE(MAX(%I), 0) FROM %I', rec.column_name, rec.table_name)
            INTO max_id;
        -- is_called = true：下一個 nextval 會回傳 max_id + 1；max_id=0 時序列重置為 1
        PERFORM setval(rec.seq, GREATEST(max_id, 1), max_id > 0);
    END LOOP;
END $$;
