# Pet Haven 寵物棲所 系統規格（開發版）

本文件整合以下來源，作為開發、測試與驗收的單一規格基準：
- `design.md`
- `system_requirements.md`
- `user_scenarios.md`
- `activity_diagram.md`

---

## 1. 文件目的與範圍

### 1.1 目的
- 提供可直接實作的功能與資料規格。
- 作為前後端、資料庫、測試案例與驗收標準的共同依據。

### 1.2 系統範圍
Pet Haven 為「寵物旅宿 + 美容預約系統」，涵蓋：
- 訪客瀏覽與會員註冊
- 統一登入與角色導向
- 會員預約與管理
- 櫃檯電話預約、付款退款、諮詢回覆、交付確認
- 美容師服務紀錄與異常回報
- 管理員資源與帳號權限管理

### 1.3 文件衝突處理原則（重要）
當來源文件敘述不一致時，採以下優先順序：
1. `system_requirements.md`
2. `user_scenarios.md`
3. `activity_diagram.md`
4. `design.md`

本版已統一關鍵差異：
- **內部員工首次登入為「強制修改密碼」**（不得略過）。
- 會員首次登入新增寵物為「建議流程」，可選擇稍後補填。

---

## 2. 角色與權限

### 2.1 角色定義
- 訪客（Guest）
- 會員（Member）
- 櫃檯人員（Front Desk）
- 美容師（Groomer）
- 系統管理員（Administrator）

### 2.2 RBAC 權限矩陣（摘要）

| 功能域 | 訪客 | 會員 | 櫃檯 | 美容師 | 管理員 |
|---|---|---|---|---|---|
| 主頁瀏覽 | O | O | O | O | O |
| 註冊 / 登入 / 忘記密碼 | O | O | O | O | O |
| 建立 / 修改 / 取消預約（自助） | X | O（受 24h 規則） | O（不受 24h 限制，但須服務開始前） | X | O（不受 24h 限制，但須服務開始前） |
| 電話預約代辦 | X | X | O | X | O |
| 寵物資料管理 | X | O（自有） | O（代辦） | O（服務所需） | O |
| 服務紀錄與異常回報 | X | X | 查看摘要 | O | 查看 |
| 付款 / 退款記錄 | X | X | O | X | 查看 |
| 顧客諮詢回覆 | X | 發問 | O | X | 查看 |
| 資源 / 帳號 / 權限管理 | X | X | X | X | O |

---

## 3. 核心流程總覽（對應活動圖）

### 3.1 訪客與登入入口
- AD-01：訪客瀏覽主頁、註冊會員。
- AD-02：統一登入，依角色導向介面。
- AD-03：內部員工首次登入強制改密碼。

### 3.2 會員預約主流程
- AD-04：會員首次登入可選擇是否先新增寵物。
- AD-05：建立單一服務預約（旅宿 / 美容）。
- AD-06：建立組合預約（旅宿 + 美容）。
- AD-07：預約中新增寵物並切換物種邏輯。
- AD-08：會員修改 / 取消預約（受 24h 規則）。

### 3.3 內部營運流程
- AD-09：櫃檯電話預約與異動（不受 24h 限制；修改/取消須在服務開始前）。
- AD-10：櫃檯付款與退款記錄。
- AD-12：美容師執行服務、記錄與異常回報。
- AD-11：美容師完成 + 櫃檯交付雙重確認，才算最終完成。

### 3.4 客服與管理流程
- AD-13：顧客諮詢與櫃檯回覆。
- AD-14：寵物特殊需求填寫與服務傳遞。
- AD-15：管理員管理資源、排班與員工帳號。

---

## 4. 功能規格（開發需求）

### 4.1 訪客與會員入口
- 提供主頁區塊：服務介紹、美容師介紹、環境導覽、顧客評價。
- 訪客未登入不可預約。
- 註冊欄位：姓名、帳號、密碼、確認密碼、電話。
- 忘記密碼：以已驗證電話進行重設流程。

### 4.2 統一登入與導向
- 所有角色使用同一登入入口。
- 登入成功後依 `role` 導向對應介面。
- 內部員工首次登入（`is_first_login = true`）必須完成改密碼，否則不得進入系統。
- 帳號若為停用狀態，禁止登入。

### 4.3 會員功能
- 可管理自有寵物資料（含特殊需求）。
- 預約流程：
	1. 選服務類型（旅宿 / 美容 / 旅宿+美容）
	2. 選寵物（單寵物自動帶入；多寵物可一次選多隻同類型寵物，詳見 5.8）
	3. 選日期與時段（顯示可 / 不可預約）
	4. 確認並送出
- 預約送出後建立預約紀錄並鎖定資源。
- 旅宿日期可用性：旅宿入住日曆透過 `GET /services/lodging-dates?pet_id=&year=&month=` 取得每日房間可用性，將「客滿或場館公休 / 房間維修覆蓋」之日期標為不可選，避免顧客選到不可用日期才在送出時被擋（詳見 5.2）。
- 多寵物預約：系統會自動拆成多筆獨立預約並為副寵物試算時段，會員可在確認頁直接調整。
- 預約清單分為「管理預約」與「歷史紀錄」兩個分頁：
	- 管理預約（`?type=upcoming`）：顯示尚未交付或未付款者，排除「已完成且已付款」與「已取消」。
	- 歷史紀錄（`?type=history`）：顯示「已完成且已付款」或「已取消」者；兩分頁互補不重疊。
	- 時間欄位以 `YYYY-MM-DD HH:mm` 呈現（美容取服務時刻；旅宿顯示入住 ~ 退房區間）。
- 可查看未來預約、歷史紀錄、預計費用。
- 可在服務完成後提交評價。
- 可提交諮詢訊息：欄位僅含 `content`，內容不可為空；列表中可看到自身歷次諮詢的狀態（未回覆 / 已回覆）與櫃檯的回覆內容、回覆時間。
- 預約草稿需支援 session 暫存，切頁返回可續填。

### 4.4 櫃檯功能
- 可依電話 / 姓名 / 帳號查詢顧客。
- 可快速建立新客戶（至少手機號碼）。
- 查看每日排程：
	- 提供搜尋欄，即時依「預約編號 / 會員姓名 / 寵物名稱」過濾（前端比對，不分大小寫）。
	- 排序：先依狀態分區（待交付 → 待客戶確認 → 待服務 → 進行中 → 已完成 → 已取消），分區內再依服務時間由近到遠（美容取 `serviceAt`，旅宿取 `checkInAt`）。
- 可代客建立預約：先以「查找會員」選定服務對象，選定後複用與會員端完全相同的預約流程（含可用 slot、旅宿房間可用性、多寵物、多時段等規則），送出時帶 `member_id` 建立到該會員名下並記錄 `created_by`。
- 可代客修改、取消預約（不受 24h 規則限制，但須在服務開始前）：於每日排程點「修改」即在該列正下方展開協助修改面板，能力與會員端一致——逐項目改美容時段（以可用 slot 選擇，連同 slot 的美容師一併更新）、取消單一服務項目、修改旅宿入住 / 退房區間。
- 取消單一服務項目採後付制：付款於服務完成後才於櫃檯結算，故取消「待服務」項目不涉退款，僅重算該筆預約 `estimated_fee`；若已無未取消項目則整筆轉「已取消」（詳見 5.5）。
- 可處理付款與退款的系統記錄。
- 可查看未回覆諮詢並回覆：列表可用 `?status=未回覆` / `?status=已回覆` 篩選；回覆 payload 為 `{ "content": "…" }`（亦相容舊鍵 `reply`），內容不可為空。回覆後系統寫入 `replied_content`、`replied_by`、`replied_at` 並更新 `status` 為「已回覆」，發問會員下次拉取 `/consultations` 即可看到回覆內容。
- 可在交付時確認並結案。

### 4.5 美容師功能
- 查看個人工作排程（時段視角）。
- 查看寵物卡片詳細資訊與注意事項。
- 填寫服務紀錄：
	- 旅宿：飲食、活動、健康、環境
	- 美容：服務項目、前後對比照
- 可提交異常回報供櫃檯交付說明。
- 完成後標記「服務完成 / 待交付」。

### 4.6 系統管理員功能
- 查看營運分析報表（營收、預約比例、熱門項目等）。
- 管理旅宿資源（房間數、物種規則、環境參數）。
- 管理美容師可承接項目與時段。
- 管理服務項目：可停用（`PUT /services/{id}/deactivate`）與重新啟用（`PUT /services/{id}/activate`）；服務管理清單同時列出啟用與停用項目，停用者顯示「啟用」按鈕以恢復。停用 / 啟用僅限管理員。
- 管理員工帳號（新增、停用、角色異動）：
	- 角色僅可為 Front Desk / Groomer，不可建立 Administrator。
	- 系統自動分配帳號：角色前綴（`fd` / `gr`）+ **4 位流水號**（同前綴最大號 +1），例：`fd0001`、`gr0001`（為四位數，非 `fd001`）。
	- 預設密碼 = `PetHaven` + 職稱大寫（`FD` / `GR`） + 手機末 3 碼（例：手機 `0900222888` 的櫃檯 → `PetHavenFD888`），必然符合密碼規則。
	- 新建帳號 `is_first_login=true`、`account_status=啟用`，首次登入強制改密碼；以 `initial_password_hash` 保存預設密碼雜湊供「新密碼不得與預設相同」驗證。
	- 建立後於畫面明確顯示系統分配的帳號與預設密碼。

### 4.7 跨角色共用功能
- 依寵物類型自動篩選服務項目與可預約時段。
- 會員、櫃檯、美容師可在權限內維護寵物資料。
- 所有關鍵操作（預約、異動、付款退款）皆需留存操作紀錄。

---

## 5. 關鍵業務規則

### 5.1 寵物類型與服務適配
- 寵物類型：
	- 貓狗
	- 倉鼠 / 天竺鼠
	- 兔子
- 不同類型影響：
	- 可選服務項目
	- 可預約時段
	- 必填或顯示的特殊需求欄位

### 5.1.1 可預約時段 slot type
`/services/available-slots` 回傳的每個 slot 物件帶 `type` 欄位，前端依此決定可否選取：

| type | 條件 | UI |
|---|---|---|
| `bookable` | 可預約 | 可點選 |
| `booked` | 該美容師同時段已有預約（resource_locks 押住） | disabled + tooltip「此時段已被預約」 |
| `pet_conflict` | 該美容師此時段沒被押，但同一寵物在其他預約中已佔用該時段（含同寵物自押其他美容師、或自押其他服務項目時段） | disabled + tooltip「與此寵物其他服務時間衝突」，slot 物件帶 `conflictReason` 文字 |
| `buffer` | 兩個服務之間 30 分鐘清潔／消毒緩衝 | 顯示但不可點 |

判斷優先序：`booked` > `pet_conflict` > `bookable`（同個美容師同時段同時兩種情況時，以「該美容師被押」為主因）。

**30 分鐘清潔 buffer 的口徑一致性（重要）**：建立預約時，新美容服務佔用的 `resource_locks` 區間為 `[service_at, service_at + duration + 30 分鐘)`（含服務後 30 分鐘清潔 buffer），衝突檢查亦以此含 buffer 的區間比對既有鎖。因此 `/services/available-slots` 判斷某 slot 是否 `booked` 時，必須以**相同含 buffer 的區間** `[slotStart, slotEnd + 30 分鐘)` 比對既有 `resource_locks`，否則會出現「選位時顯示可選、按確認時卻被後端以『美容師在該時段已有預約』擋下」的不一致（例如新服務結束後 0–30 分鐘內剛好有既有預約）。

同寵物衝突的範圍：
- 觀察的預約狀態為 `待服務`、`服務完成_待交付`、`待客戶確認`。
- 比對對象為這些預約的 `appointment_service_items` 區間，`item_status` 不為 `已取消`。
- `/services/available-dates` 月曆同樣納入這個檢查：當月某日的所有 slot 都是 `booked` / `pet_conflict` 時，該日 status = `no_slots`，不顯示為可預約。

「本次預約」內 cross-row 衝突（前端負責）：
- 確認頁與「調整」Sheet 在 render slot 時會額外比對同寵物本次預約中其他 row 已選的 `(date, time, service.durationMin)`，命中者把原本是 `bookable` / `buffer` 的 slot 升級成 `pet_conflict`，tooltip 改顯示「與本次預約另一項服務時段重疊」。
- 比對方式：以 "HH:MM" 字串字典序作 interval overlap（`start < other_end && end > other_start`），不打額外 API。
- 主寵物使用 `grooming_items` 列表為來源，副寵物使用 `pet_plans[pet_id]` 列表，row 自身會被排除。

### 5.2 旅宿 + 美容組合預約
- 先選旅宿入住 / 退房區間。
- 再於旅宿區間內選美容日期與時段。
- 若區間內無美容可用時段，提示改期或改為單獨美容。
- 建立預約時須同時鎖定旅宿與美容資源；任一失敗則整筆回滾。

### 5.2.1 旅宿房間可用性（入住日曆預檢）
- 旅宿入住日曆透過 `GET /services/lodging-dates?pet_id=&year=&month=` 取得該寵物類型當月每日可入住性，回傳每日 `status`：`available` / `no_resource`（客滿或公休 / 維修）/ `past`。
- 入住日 D 對應一晚住宿區間 = `[D 15:00, D+1 11:00 + 30 分鐘清潔 buffer)`，與 `AppointmentServlet` 建立旅宿時鎖房（`check_out_at + 30 分鐘`）的口徑一致。
- 某房間若在該區間有未刪除的 `resource_locks`（`lock_type='room'`）、或被未取消的 `resource_closures`（場館公休 `target_kind='all'` 或房間維修 `target_kind='lodging_room'`）覆蓋，即視為不可用；當該寵物類型所有 `is_active` 房間皆不可用時，該日 `no_resource`。
- 前端入住日曆把 `no_resource` 日期標為不可點（灰底刪除線 + tooltip），杜絕「選位可選、確認被擋」的落差。

### 5.3 修改與取消規則（24 小時）
- 會員：
	- 距服務開始 > 24h：可修改 / 取消
	- <= 24h：不可線上自助修改或取消，需聯繫櫃檯
- 櫃檯：可不受 24h 限制協助修改 / 取消，但僅限服務開始前，並記錄操作人員。
- 管理員：可不受 24h 限制協助修改 / 取消，但僅限服務開始前，並記錄操作人員。
- 服務進行中：不可取消預約。

### 5.4 服務完成雙重確認
- 步驟 1：美容師標記服務完成，狀態變更為「服務完成 / 待交付」。
- 步驟 2：櫃檯確認交付，狀態變更為「已完成」。
- 只有「已完成」才開放會員評價。

### 5.5 付款與退款
- 付款方式為實體金流（現金）。
- 系統職責：
	- 自動計算應付金額
	- 記錄實際付款 / 退款金額、方式、時間
	- 更新付款狀態（待付款 / 已付款 / 已退款）
- 退款不可超過原付款金額，不可重複退款。
- **後付制：取消尚未交付項目不涉退款**。因付款於服務完成後才於櫃檯結算，取消「待服務」狀態的單一服務項目（會員或櫃檯）不產生任何 `payment_records` 退款列，僅重算該筆預約的 `estimated_fee`（= 未取消項目價格總和）；若取消後該筆預約已無未取消項目，整筆轉「已取消」。API 回應以 `removedItemPrice`（被移除項目原價，僅供顯示金額變動）與 `newEstimatedFee` 表示，**不得**回傳會被誤解為退款的 `refund` 欄位；前端訊息亦不得宣稱退費。
	- 真正的退款只發生在「已付款」後由前台於退款流程（`POST /payments/refund`）開立，與項目取消是兩條不同路徑。

### 5.6 寵物特殊需求
- 可記錄：飲食、用藥（藥名/劑量/頻率）、行為特性、群養設定。
- 小動物額外：溫濕度偏好、跑輪/隧道等環境需求。
- 特殊需求需自動帶入預約備註與美容師服務頁。
- 若特殊需求未完整達成，需異常回報並在交付時提示櫃檯說明。

### 5.7 預約草稿暫存
- 同次登入中，未送出的預約資料需保留於 session。
- 會員切頁返回後可恢復草稿繼續填寫。
- 草稿中包含 `petIds`（多寵物清單）與 `groomingItems`（多筆美容時段），舊版單寵物 `petId` 仍向下相容。

### 5.8 多寵物預約
- 同次預約可選多隻同類型寵物（如兩隻貓），系統送出時拆成多筆獨立預約（各自有 appointment_no 與獨立資源鎖定），方便後續分別修改與紀錄。
- 不同類型寵物不可一起預約：選擇第一隻寵物後，類型不同的寵物卡片以淡灰顯示並 disabled。
- 預估費用 = 單寵物費用 × 寵物數（旅宿費 × 晚數 + 美容費）。
- 旅宿時間（入住、退房）所有寵物共用；旅宿房間獨立鎖定。
- 多寵物自動排程（僅美容服務，在「確認預約」頁觸發試算）：
	- 主寵物（清單第 1 隻）的時段由會員手動指定。
	- 副寵物逐隻、逐筆 row 套用以下優先序：
		- 主寵物指定美容師 → 找同師、晚於主時段最近 bookable；找不到改往前找；皆無則改抓其他師同時段（最後 fallback）。
		- 主寵物隨機分配 → 找同時段任美容師可用 bookable；找不到順延到任美容師更晚的 bookable。
	- 跨副寵物共享「已佔用 (date, groomer_id, time)」清單，避免互撞。
	- 「下一個 bookable」直接採用 `/services/available-slots` 回傳清單之 type=bookable 項目，buffer 已由後端處理。
	- 任何排程結果可由會員在確認頁透過每筆 row 旁的「調整」按鈕直接修改：
		- 點下開啟底部 Sheet，內含「日期 / 美容師 / 時段」三個 picker
		- Sheet 載入時自動拉該寵物該日該服務的 `/services/available-slots` 結果
		- 切換日期時時段與美容師會清空、重新載 slots
		- 切換美容師時若原時段在新美容師仍可預約則保留，否則清空（與主寵物選擇邏輯一致）
		- 「儲存」寫回對應 row（主寵物寫 `grooming_items`、副寵物寫 `pet_plans`）；若調整的是主寵物，會自動觸發 `compute_pet_plans` 重新試算副寵物
	- 排不到的 row 以紅字提示「無法自動排程，請手動設定」，必須透過「調整」按鈕補齊後才能送出。
- 多寵物送出後若中途某筆失敗，前面已建立的預約不會自動回滾，錯誤訊息會回報給會員，由會員或櫃檯後續處理。

### 5.9 美容服務同日限制
- 「純美容」預約（booking_type == 美容）的所有美容時段必須是同一天，不得跨日。
	- UI：副 row 月曆強制鎖定到第一筆 row 的日期；第一筆 row 改日期時，其他 row 自動同步該日期、清空時間/美容師。
	- 後端送出前驗證：所有 `grooming_items` 的 `service_at` 日期部分必須相同，否則拒絕。
- 「旅宿+美容」預約不在此限：美容時段仍可分散在住宿區間內任一日。

---

## 6. 欄位驗證規格（前後端一致）

### 6.1 帳號與密碼
- 帳號：4-20 字元英數字，唯一。
- 密碼：至少 8 字元；變更密碼（含首次改密碼）另要求含大寫字母、小寫字母與數字各至少一個。
- 內部員工帳號由系統自動產生，格式為前綴（`fd` / `gr`）+ **4 位流水號**（例：`fd0001`、`gr0001`；為四位數，登入時勿誤打成 `fd001`）。
- 內部員工預設密碼 = `PetHaven` + 職稱大寫（`FD` / `GR`） + 手機末 3 碼（例：`PetHavenFD888`）。
- 內部員工首次改密碼：新密碼不得與預設密碼相同（後端以 `initial_password_hash` 比對），亦不得與當前密碼相同。

### 6.2 電話
- 台灣手機格式：`09` 開頭，共 10 碼。
- 會員電話不可重複綁定不同帳號。

### 6.3 寵物資料
- 寵物類型必填。
- 年齡若有填，需為正整數。
- 照片格式：JPG / PNG。
- 上傳時需自動檢測檔案大小；若原始檔超過 5MB，系統應先自動壓縮後再接受，壓縮後檔案大小需 <= 5MB。
- 若檔案格式不支援或自動壓縮失敗，系統需拒絕上傳並顯示提示。

### 6.4 金額
- 付款金額：正整數且不可為 0。
- 退款金額：正整數、不可為 0、不可超過原付款。

### 6.5 查詢與諮詢
- 櫃檯查詢字串長度至少 2 字元。
- 諮詢內容不可為空。
- 諮詢資料無主旨欄位，列表 UI 以建立時間 + 內容摘要呈現。
- 櫃檯端列表預設可帶 `?status=未回覆` 取得待處理清單；不傳則回所有諮詢。
- 回覆 payload 為 `{ "content": "…" }`，內容不可為空；回覆完成後 `status` 改為「已回覆」，並寫入 `replied_content`、`replied_by`、`replied_at`。

---

## 7. 狀態機規格

### 7.1 預約狀態（Appointment Status）
- `待服務`
- `待客戶確認`（因資源異動 / 公休 / 維修觸發，需客戶或櫃檯確認改派；詳見 FR-AD-07 / FR-AD-07-A）
- `進行中`
- `服務完成_待交付`
- `已完成`
- `已取消`

狀態轉移：
- 建立預約 -> `待服務`
- 資源異動（公休 / 維修 / 請假）影響既有預約 -> `待客戶確認`（寫入 `confirm_required_reason` 與 `reassignment_snapshot`）
- 客戶接受改派 / 櫃檯代為接受 / 系統逾時自動接受，或櫃檯-管理員協助修改成功 -> 回到 `待服務`
- 服務開始 -> `進行中`（進行中不可取消）
- 美容師標記完成 -> `服務完成_待交付`
- 櫃檯確認交付 -> `已完成`
- 會員或櫃檯（服務開始前）取消、或「待客戶確認」客戶 / 櫃檯取消 -> `已取消`

### 7.2 付款狀態（Payment Status）
- `待付款`
- `已付款`
- `已退款`

### 7.3 諮詢狀態（Consultation Status）
- `未回覆`
- `已回覆`

### 7.4 帳號狀態（Account Status）
- `啟用`
- `停用`

---

## 8. 資料模型規格（實作建議）

### 8.1 核心資料表
- `users`
	- 欄位：id, name, account, password_hash, initial_password_hash, phone, role, account_status, is_first_login, password_reset_unlocked, created_at, updated_at
	- `initial_password_hash`：內部員工預設密碼雜湊，供首次改密碼驗證「不得與預設相同」，首次改密碼後可清為 null。
	- `password_reset_unlocked`：櫃檯是否已為該帳號手動解鎖密碼重設；重設成功後回 false。
	- 約束：account unique（4-20 英數字）, phone unique；account / password_hash 對「由櫃檯建立尚未設定登入憑證」的會員可為 null。
- `pets`
	- 欄位：id, owner_user_id, name, pet_type, breed, age, vaccine_info, photo_url, has_special_needs, created_at, updated_at
- `pet_special_needs`
	- 欄位：id, pet_id, diet_notes, medication_name, medication_dose, medication_frequency, behavior_notes, can_group_housing, env_temp_pref, env_humidity_pref, env_enrichment_notes
- `services`
	- 欄位：id, service_type, name, duration_min, price, is_active
	- 適用寵物類型存於 `service_pet_types` join table（services 1:N service_pet_types，欄位 service_id, pet_type_scope），非直接欄位。
	- `is_active`：可由管理員停用（false）/ 重新啟用（true）。
- `appointments`
	- 欄位：id, appointment_no, member_user_id, pet_id, booking_type, status, payment_status, estimated_fee, check_in_at, check_out_at, service_at, notes, confirm_required_reason, reassignment_snapshot, triggered_by_closure_id, pending_since, created_by, created_at, updated_at
	- `confirm_required_reason` / `reassignment_snapshot` / `triggered_by_closure_id` / `pending_since`：支援「待客戶確認」流程（異動原因、前後資源對照 snapshot、觸發異動 id、進入待確認的時間）。
- `appointment_service_items`
	- 欄位：id, appointment_id, service_id, assigned_groomer_id, start_at, end_at, item_status
- `resource_locks`
	- 欄位：id, lock_type, resource_id, appointment_id, start_at, end_at, created_at
	- 約束：同一資源同時段不可重疊（避免重複占位）
- `service_records`
	- 欄位：id, appointment_id, groomer_user_id, record_type, content_json, before_photo_urls, after_photo_urls, completed_at
- `incident_reports`
	- 欄位：id, appointment_id, groomer_user_id, severity, content, acknowledged_by_front_desk, created_at
- `payment_records`
	- 欄位：id, appointment_id, type(payment/refund), amount, method, paid_at, operator_user_id
- `consultations`
	- 欄位：id, member_user_id, content, status, replied_by, replied_content, replied_at, created_at
- `reviews`
	- 欄位：id, appointment_id, member_user_id, rating, content, photo_urls, created_at
- `audit_logs`
	- 欄位：id, operator_user_id, action_type, target_type, target_id, before_json, after_json, created_at

### 8.2 交易與一致性
- 預約建立 / 修改 / 取消必須在 transaction 中執行。
- 涉及資源占用的操作，需先檢查再鎖定，失敗即回滾。
- 建議採樂觀鎖 + 資料庫約束雙保險。
- 多寵物預約以「每隻寵物一次 `POST /appointments`」的方式逐筆建立；每筆預約各自包在 transaction 中，避免單筆失敗影響其他寵物的成功預約。前端依序送出，若中途失敗即停止後續寵物的建立並回報。
- **序列校正（種子資料）**：`database/init.sql` 以明確 id 值插入種子資料；在 PostgreSQL 手動指定 SERIAL 欄位不會推進其序列，會導致序列值落後於實際 `MAX(id)`，使第一次由程式新增資料時 `nextval` 撞上既有 id 而報 `duplicate key value violates unique constraint`。因此 `init.sql` 結尾須對所有 SERIAL 主鍵序列執行 `setval` 校正到各表現有 `MAX(id)`（已內含一段自動掃描 public schema 序列並校正的 `DO $$ ... $$` 區塊）。

---

## 9. 非功能需求（開發驗收基準）

### 9.1 效能
- 一般頁面載入：<= 3 秒。
- 可預約時段查詢：<= 2 秒。
- 關鍵操作（登入、建立/修改/取消預約）確認：<= 3 秒。

### 9.2 安全
- 所有功能需登入授權後存取。
- 依角色限制 API 與頁面權限。
- 密碼需加密儲存，不可明文。
- 防止越權存取（不可透過改參數看他人資料）。
- 關鍵行為需審計紀錄。

### 9.3 可用性
- 主要介面與訊息採繁體中文。
- 錯誤提示需友善且即時。
- 介面風格：溫暖、療癒、安心（米白/奶茶 + 莫蘭迪綠/霧藍）。
- 元件圓角風格維持一致（24px+）。

### 9.4 可靠度與可維護性
- 預約操作失敗必須可回滾。
- 模組化設計，支援擴充服務類型與寵物類型。
- 管理員可在不改核心程式下調整服務與資源規則。

---

## 10. 模組切分建議（供實作）

- `auth`：登入、重設密碼、首次改密碼、RBAC
- `member`：會員主介面、寵物管理、預約流程、草稿暫存、歷史與評價
- `booking`：可預約時段計算、資源鎖定、交易一致性
- `frontdesk`：電話預約、付款退款、諮詢回覆、交付確認
- `groomer`：排程、服務紀錄、異常回報、完成標記
- `admin`：報表、資源管理、員工帳號與權限
- `common`：檔案上傳、通知、審計紀錄、錯誤碼

---

## 11. MVP 驗收清單

- 可完成五種角色登入導向與權限控管。
- 會員可完成旅宿 / 美容 / 組合預約，且資源不重複占位。
- 會員 24h 規則正確生效；櫃檯/管理員可在服務開始前覆寫處理。
- 美容師完成標記 + 櫃檯交付確認後才可評價。
- 付款退款可正確記錄且有金額驗證。
- 特殊需求可從寵物資料傳遞到服務紀錄與交付說明。
- 關鍵操作均有審計紀錄，並符合效能與安全基準。