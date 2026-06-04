Feature: 建立預約
  會員、櫃檯、管理員可建立預約；訪客與美容師不可

  Rule: 訪客未登入不可建立預約

    Example: 訪客嘗試建立預約，操作失敗
      Given 使用者未登入
      When 使用者送出「建立預約」請求，帶入底下資料
        | field        | value      |
        | service_type | 美容        |
        | pet_id       | pet-001    |
        | date         | 2026-05-01 |
        | slot         | 10:00      |
      Then 操作失敗

  Rule: 美容師不可建立預約

    Example: 美容師嘗試建立預約，操作失敗
      Given 使用者以「美容師」身份登入
      When 使用者送出「建立預約」請求，帶入底下資料
        | field        | value      |
        | service_type | 美容        |
        | pet_id       | pet-001    |
        | date         | 2026-05-01 |
        | slot         | 10:00      |
      Then 操作失敗

  Rule: 預約送出後建立預約紀錄並鎖定對應資源

    Example: 會員成功建立美容預約
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「建立預約」請求，帶入底下資料
        | field        | value      |
        | service_type | 美容        |
        | pet_id       | pet-001    |
        | date         | 2026-05-01 |
        | slot         | 10:00      |
      Then 操作成功
      Then 新預約的 status 為「待服務」
      Then 新預約的 service_type 為「美容」

    Example: 會員成功建立旅宿預約
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「建立預約」請求，帶入底下資料
        | field        | value      |
        | service_type | 旅宿        |
        | pet_id       | pet-001    |
        | check_in     | 2026-05-01 |
        | check_out    | 2026-05-03 |
      Then 操作成功
      Then 新預約的 status 為「待服務」
      Then 新預約的 service_type 為「旅宿」

  Rule: 旅宿+美容組合預約須先選旅宿區間，再於區間內選美容時段

    Example: 會員成功建立旅宿+美容組合預約
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「建立預約」請求，帶入底下資料
        | field          | value      |
        | service_type   | 旅宿+美容   |
        | pet_id         | pet-001    |
        | check_in       | 2026-05-01 |
        | check_out      | 2026-05-05 |
        | grooming_date  | 2026-05-03 |
        | grooming_slot  | 14:00      |
      Then 操作成功
      Then 新預約的 service_type 為「旅宿+美容」
      Then 新預約的 status 為「待服務」

  Rule: 旅宿+美容組合預約，若區間內無美容可用時段，提示改期或改為單獨美容

    Example: 旅宿區間內無可用美容時段，提示使用者
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      And 旅宿區間「2026-06-01」至「2026-06-03」內無美容可用時段
      When 使用者送出「建立預約」請求，帶入底下資料
        | field         | value      |
        | service_type  | 旅宿+美容   |
        | pet_id        | pet-001    |
        | check_in      | 2026-06-01 |
        | check_out     | 2026-06-03 |
        | grooming_date | 2026-06-02 |
        | grooming_slot | 10:00      |
      Then 操作失敗

  Rule: 旅宿+美容組合預約，任一資源鎖定失敗則整筆回滾

    Example: 旅宿資源鎖定失敗，整筆預約回滾
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      And 旅宿資源在「2026-05-01」至「2026-05-05」已無可用房間
      When 使用者送出「建立預約」請求，帶入底下資料
        | field         | value      |
        | service_type  | 旅宿+美容   |
        | pet_id        | pet-001    |
        | check_in      | 2026-05-01 |
        | check_out     | 2026-05-05 |
        | grooming_date | 2026-05-03 |
        | grooming_slot | 14:00      |
      Then 操作失敗

  Rule: 時段以 30 分鐘為最小單位，且不可選擇當下時間之前的時段

    Example: 會員在美容預約流程中，日曆顯示當月每天可預約狀態
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者進入「選擇美容日期」步驟
      Then 日曆上可預約的日期以綠色顯示
      Then 日曆上已額滿（無可用時段）的日期以橘色顯示
      Then 日曆上無服務資源（無美容師排班）的日期以灰色顯示
      Then 過去的日期以灰色標示為不可選

    Example: 會員選擇今天為美容日期，過去時段不可選
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      And 今天有美容師可服務
      When 使用者選擇「今天」為美容日期
      Then 可選時段中不包含已過去的時段

    Example: 選擇美容師後，時段以「服務時長 + 30 分鐘消毒緩衝」為單位呈現 button
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」，類型為「狗」
      And 美容師「groomer-001」上班時間為「09:00」至「17:00」
      And 服務「洗澡剪毛」時長為 60 分鐘
      When 使用者選擇「2026-06-10」並選擇美容師「groomer-001」
      Then 可選時段 button 依序為「09:00–10:00」「10:30–11:30」「12:00–13:00」等以此類推
      Then 每個時段結束後有 30 分鐘消毒緩衝顯示

    Example: 旅宿入住/退房時間以 30 分鐘為單位選擇，不可選過去時間
      Given 使用者以「會員」身份登入
      When 使用者進入「選擇旅宿日期」步驟並選擇今天為入住日期
      Then 入住時間選擇區只顯示 30 分鐘為單位的時間按鈕（如 09:00、09:30、10:00…）
      Then 已過去的時間按鈕以淺色標示為不可選

  Rule: 系統依寵物類型自動篩選可用服務項目與時段

    Example: 選擇貓咪後，僅顯示適用貓的服務項目
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-cat-001」，類型為「貓」
      When 使用者送出「查詢可用服務」請求，帶入底下資料
        | field  | value    |
        | pet_id | pet-cat-001 |
      Then 系統回傳的服務清單中每筆服務的 pet_type_scope 皆包含「貓」

    Example: 選擇倉鼠後，不顯示僅適用貓狗的服務項目
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-hamster-001」，類型為「倉鼠」
      And 服務「洗澡剪毛」的 pet_type_scope 僅包含「貓」與「狗」
      When 使用者送出「查詢可用服務」請求，帶入底下資料
        | field  | value          |
        | pet_id | pet-hamster-001 |
      Then 系統回傳的服務清單中不包含「洗澡剪毛」

    Example: 篩出可用服務後，系統再與美容師可用時段取交集
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-dog-001」，類型為「狗」
      And 服務「美容」適用「狗」
      And 美容師「groomer-001」在「2026-05-01」有可用時段「10:00-12:00」
      When 使用者送出「查詢可用時段」請求，帶入底下資料
        | field   | value      |
        | pet_id  | pet-dog-001 |
        | date    | 2026-05-01 |
      Then 系統回傳的可用時段包含「10:00」

  Rule: 多寵物預約僅允許同類型寵物，並拆成多筆獨立預約

    Example: 會員選兩隻同類型寵物，系統建立兩筆獨立預約
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-cat-001」，類型為「貓」
      And 寵物資料已存在，pet_id 為「pet-cat-002」，類型為「貓」
      When 使用者送出「建立預約」請求，帶入底下資料
        | field        | value                       |
        | service_type | 美容                         |
        | pet_ids      | pet-cat-001, pet-cat-002    |
        | date         | 2026-07-01                  |
        | slot         | 09:00                       |
      Then 操作成功
      Then 系統為「pet-cat-001」建立一筆預約，status 為「待服務」
      Then 系統為「pet-cat-002」建立一筆預約，status 為「待服務」
      Then 兩筆預約有不同的 appointment_no

    Example: 會員嘗試選不同類型寵物，UI 阻擋
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-cat-001」，類型為「貓」
      And 寵物資料已存在，pet_id 為「pet-dog-001」，類型為「狗」
      When 使用者在「選擇寵物」步驟先選了「pet-cat-001」
      Then 「pet-dog-001」的卡片以淡灰顯示為不可選
      Then 點擊「pet-dog-001」不會觸發加入清單

    Example: 多寵物預約的預估費用為單寵物費用 × 寵物數
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-cat-001」，類型為「貓」
      And 寵物資料已存在，pet_id 為「pet-cat-002」，類型為「貓」
      And 服務「全套美容」單筆費用為「1800」
      When 使用者在「選擇寵物」步驟選了「pet-cat-001」與「pet-cat-002」
      And 勾選「全套美容」服務
      Then 確認頁顯示「預估費用」為「3600」

  Rule: 多寵物美容自動排程（在確認預約頁觸發）

    Example: 主寵物指定美容師時，副寵物自動順延同一美容師的下一個 bookable
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-cat-001」，類型為「貓」
      And 寵物資料已存在，pet_id 為「pet-cat-002」，類型為「貓」
      And 美容師「groomer-Vivian」在「2026-07-01」的可用時段為「09:00」「13:00」「15:30」
      When 使用者選了「pet-cat-001」與「pet-cat-002」
      And 主寵物「pet-cat-001」選了美容師「groomer-Vivian」與時段「09:00」
      And 使用者進入「確認預約」步驟
      Then 副寵物「pet-cat-002」的時段自動排為「13:00」、美容師為「groomer-Vivian」

    Example: 主寵物隨機分配時，副寵物優先排到同時段不同美容師
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-cat-001」，類型為「貓」
      And 寵物資料已存在，pet_id 為「pet-cat-002」，類型為「貓」
      And 美容師「groomer-A」與「groomer-B」在「2026-07-01 09:00」皆有可用時段
      When 使用者選了「pet-cat-001」與「pet-cat-002」
      And 主寵物「pet-cat-001」隨機分配，並選了時段「09:00」（系統自動帶 groomer-A）
      And 使用者進入「確認預約」步驟
      Then 副寵物「pet-cat-002」的時段排為「09:00」、美容師為「groomer-B」

    Example: 自動排程無解時，副寵物的 row 留空並提示手動設定
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-cat-001」，類型為「貓」
      And 寵物資料已存在，pet_id 為「pet-cat-002」，類型為「貓」
      And 美容師「groomer-Vivian」在「2026-07-01」僅剩一個 bookable「09:00」
      When 使用者選了「pet-cat-001」與「pet-cat-002」
      And 主寵物「pet-cat-001」選了美容師「groomer-Vivian」與時段「09:00」
      And 使用者進入「確認預約」步驟
      Then 副寵物「pet-cat-002」的時段顯示「無法自動排程，請手動設定」
      Then 「確認送出預約」按鈕在會員手動補齊「pet-cat-002」時段前無法觸發

  Rule: 確認預約頁可透過「調整」按鈕修改任一寵物的服務時間

    Example: 會員在確認頁透過 Sheet 調整副寵物的時段
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-cat-001」，類型為「貓」
      And 寵物資料已存在，pet_id 為「pet-cat-002」，類型為「貓」
      And 主寵物「pet-cat-001」於「2026-07-01 09:00」、美容師「groomer-Vivian」
      And 系統已自動為「pet-cat-002」排到「2026-07-01 13:00」、美容師「groomer-Vivian」
      When 使用者在確認頁點「pet-cat-002」row 旁的「調整」按鈕
      Then 底部 Sheet 開啟，顯示「日期 / 美容師 / 時段」三個 picker
      Then Sheet 內預設帶入「2026-07-01、groomer-Vivian、13:00」
      When 使用者在 Sheet 內改選時段「15:30」並按「儲存」
      Then Sheet 關閉
      Then 確認頁「pet-cat-002」的時段更新為「2026-07-01 15:30」
      Then 「確認送出預約」按鈕仍可觸發

    Example: 在 Sheet 內切換日期會清空時段並重新載入可用時段
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-cat-001」，類型為「貓」
      And 寵物資料已存在，pet_id 為「pet-cat-002」，類型為「貓」
      When 使用者打開「pet-cat-002」的調整 Sheet
      And 使用者把日期從「2026-07-01」改為「2026-07-02」
      Then Sheet 內的時段被清空
      Then Sheet 內的美容師選擇被重設為「隨機分配」
      Then Sheet 重新載入「2026-07-02」的可用 slot 清單

    Example: 在 Sheet 內切換美容師，若原時段仍可預約則保留
      Given 使用者以「會員」身份登入
      And 使用者已打開某 row 的調整 Sheet
      And Sheet 內已選擇時段「13:00」、美容師「groomer-Vivian」
      And 美容師「groomer-Ann」在同日「13:00」亦可預約
      When 使用者把美容師從「groomer-Vivian」切換為「groomer-Ann」
      Then 時段「13:00」仍保持為已選狀態

    Example: 在 Sheet 內切換美容師，若原時段於新美容師不可預約則清空
      Given 使用者以「會員」身份登入
      And 使用者已打開某 row 的調整 Sheet
      And Sheet 內已選擇時段「13:00」、美容師「groomer-Vivian」
      And 美容師「groomer-Ann」在同日「13:00」並無可預約時段
      When 使用者把美容師從「groomer-Vivian」切換為「groomer-Ann」
      Then 時段「13:00」被清空，使用者需重新選擇

    Example: 調整主寵物 row 時系統自動重新試算副寵物排程
      Given 使用者以「會員」身份登入
      And 主寵物「pet-cat-001」與副寵物「pet-cat-002」已自動排程完畢
      When 使用者透過「調整」Sheet 將主寵物時段從「09:00」改為「13:00」並儲存
      Then 系統重新呼叫排程演算法為副寵物計算新時段
      Then 副寵物的時段同步更新（同師則順延、隨機則同時段不同師）

    Example: 跨副寵物之間不互撞同師同時段
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-cat-001」「pet-cat-002」「pet-cat-003」，類型皆為「貓」
      And 美容師「groomer-Vivian」在「2026-07-01」的可用時段為「09:00」「13:00」「15:30」
      When 使用者選了三隻寵物
      And 主寵物「pet-cat-001」選了「groomer-Vivian」與「09:00」
      And 使用者進入「確認預約」步驟
      Then 「pet-cat-002」的時段為「13:00」、美容師為「groomer-Vivian」
      Then 「pet-cat-003」的時段為「15:30」、美容師為「groomer-Vivian」

  Rule: 純美容預約所有時段必須在同一天

    Example: 會員嘗試把第二筆美容時段選到不同日，UI 阻擋
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者在純美容預約流程中為第 1 筆時段選了「2026-07-01」
      Then 第 2 筆時段的月曆中，除了「2026-07-01」以外的日期皆為不可選

    Example: 會員把第一筆時段改成新日期，後續筆數同步重設
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      And 使用者已為第 1、2 筆時段都選了「2026-07-01」與不同時段
      When 使用者把第 1 筆時段的日期改為「2026-07-02」
      Then 第 2 筆時段的日期自動同步為「2026-07-02」
      Then 第 2 筆時段的時間與美容師被清空，需要重新選擇

    Example: 後端送出前驗證純美容時段日期不一致時拒絕
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「建立預約」請求，帶入底下資料
        | field         | value                                                |
        | service_type  | 美容                                                  |
        | pet_id        | pet-001                                              |
        | grooming_items| 2026-07-01 09:00 全套美容；2026-07-02 14:00 基礎洗澡  |
      Then 操作失敗，錯誤訊息為「純美容預約所有時段需在同一天」

    Example: 旅宿+美容預約的美容時段可分散於住宿區間任一日
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「建立預約」請求，帶入底下資料
        | field         | value                                                |
        | service_type  | 旅宿+美容                                             |
        | pet_id        | pet-001                                              |
        | check_in      | 2026-07-01                                           |
        | check_out     | 2026-07-05                                           |
        | grooming_items| 2026-07-02 10:00 全套美容；2026-07-04 14:00 基礎洗澡  |
      Then 操作成功

  Rule: 所有預約操作須留存 audit_log

    Example: 會員建立預約後，audit_log 有對應紀錄
      Given 使用者以「會員」身份登入
      And 寵物資料已存在，pet_id 為「pet-001」
      When 使用者送出「建立預約」請求，帶入底下資料
        | field        | value      |
        | service_type | 美容        |
        | pet_id       | pet-001    |
        | date         | 2026-05-01 |
        | slot         | 10:00      |
      Then 操作成功
      Then audit_log 有一筆對應「建立預約」的操作紀錄

  Rule: 同隻寵物現有未結案預約佔用的時段，在時段選擇器中標示為衝突且不可選

    Example: 同寵物已有「待服務」預約，picker 中該時段顯示為 pet_conflict
      Given 使用者以「會員」身份登入
      And 寵物「pet-001」已有一筆「待服務」預約於「2026-06-16 14:00-15:30」（美容師 A）
      When 使用者查詢 `/services/available-slots?pet_id=pet-001&date=2026-06-16`
      Then 回傳的 slot 清單中，美容師 A 的「14:00-15:30」slot 之 `type` 為「booked」
      And 其他美容師同一時段的 slot 之 `type` 為「pet_conflict」，且帶 `conflictReason` 文字「與此寵物其他服務時間衝突」
      And 其他未重疊的時段仍為 `bookable`

    Example: 月曆 `/services/available-dates` 對應日子是否仍 available 由衝突檢查同步判斷
      Given 使用者以「會員」身份登入
      And 寵物「pet-001」在「2026-06-16」整日的所有可生成 slot 都被「booked」或「pet_conflict」覆蓋
      When 使用者查詢 `/services/available-dates?pet_id=pet-001&year=2026&month=6`
      Then 「2026-06-16」的 status 為「no_slots」

  Rule: 可用時段的 booked 判斷須納入新服務的 30 分鐘清潔 buffer（與建立預約口徑一致）
  # 建立時新美容鎖區間 = [service_at, service_at + duration + 30 分鐘)，衝突檢查亦以此比對。
  # 因此 available-slots 判斷 booked 時須以 [slotStart, slotEnd + 30 分鐘) 比對既有鎖，
  # 否則會「選位可選、確認被擋（美容師在該時段已有預約）」。

    Example: 既有預約結束後 30 分鐘內的時段，在選位時即標為不可選
      Given 美容師 A 已有一筆「09:00 開始、60 分鐘」的美容預約（鎖至 10:30，含 buffer）
      When 使用者查詢同日該美容師的可用時段
      Then 「10:00」起算的時段不會回傳為 bookable（其鎖區間 10:00–11:30 與既有鎖 09:00–10:30 重疊）
      Then 不會發生「選位顯示可選、送出卻被以『美容師在該時段已有預約』擋下」的情況

  Rule: 旅宿入住日曆依房間可用性把不可入住日標為不可選（GET /services/lodging-dates）
  # 入住日 D 的住宿區間 = [D 15:00, D+1 11:00 + 30 分鐘 buffer)。
  # 該寵物類型所有 is_active 房間皆被 room lock 或公休/維修覆蓋時，該日 status = no_resource。

    Example: 全部同型房客滿或公休的入住日標為 no_resource，前端不可選
      Given 使用者以「會員」身份登入
      And 寵物「pet-dog」為「狗」，且「2026-06-06」有「場館公休」
      When 使用者查詢 `/services/lodging-dates?pet_id=pet-dog&year=2026&month=6`
      Then 「2026-06-06」的 status 為「no_resource」
      Then 入住日曆將「2026-06-06」標為不可選（灰底刪除線並提示原因）

  Rule: 櫃檯代客建立預約，複用會員端預約流程並建立到指定會員名下

    Example: 櫃檯先查找會員、選定後以會員端流程建立預約
      Given 使用者以「櫃檯人員」身份登入
      And 已於「查找會員」選定會員「member01」（user_id 為「u-009」）
      When 櫃檯透過會員端預約流程選妥寵物 / 服務 / 時段並送出，請求帶 member_id 為「u-009」
      Then 操作成功
      Then 該預約的 member_user_id 為「u-009」（建立到該會員名下）
      Then 該預約的 created_by 為操作的櫃檯人員
      Then 代客建立沿用會員端所有規則（可用 slot、旅宿房間可用性、多寵物、多時段）
