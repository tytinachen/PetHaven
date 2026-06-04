Feature: 修改預約
  會員可在距服務開始 > 24h 時自助修改預約；櫃檯與管理員不受 24h 限制，但修改仍須在服務開始前。
  可修改欄位：旅宿預約可改入住/退房日期；美容預約可改服務日期與時段；旅宿+美容組合兩者皆可改。
  服務類型（booking_type）與寵物（pet_id）不可修改。
  資源鎖定策略：先嘗試鎖定新資源，成功後才釋放舊鎖；若新資源不可用則整筆修改失敗回滾，舊鎖保留。

  Rule: 會員距服務開始 > 24h 可修改預約

    Example: 會員修改美容預約的服務日期與時段成功
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」，booking_type 為「美容」，距服務開始為「48小時」
      When 使用者送出「修改預約」請求，appointment_id 為「appt-001」，帶入底下資料
        | field      | value      |
        | service_at | 2026-05-10T14:00:00 |
      Then 操作成功
      Then 預約「appt-001」的 service_at 為「2026-05-10T14:00:00」

    Example: 會員修改旅宿預約的入住/退房日期成功
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-005」，狀態為「待服務」，booking_type 為「旅宿」，距服務開始為「48小時」
      When 使用者送出「修改預約」請求，appointment_id 為「appt-005」，帶入底下資料
        | field        | value      |
        | check_in_at  | 2026-05-10 |
        | check_out_at | 2026-05-13 |
      Then 操作成功
      Then 預約「appt-005」的 check_in_at 為「2026-05-10」
      Then 預約「appt-005」的 check_out_at 為「2026-05-13」

    Example: 會員嘗試修改服務類型，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-006」，狀態為「待服務」，booking_type 為「美容」，距服務開始為「48小時」
      When 使用者送出「修改預約」請求，appointment_id 為「appt-006」，帶入底下資料
        | field        | value |
        | booking_type | 旅宿   |
      Then 操作失敗

    Example: 會員嘗試修改寵物，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-007」，狀態為「待服務」，booking_type 為「美容」，距服務開始為「48小時」
      When 使用者送出「修改預約」請求，appointment_id 為「appt-007」，帶入底下資料
        | field  | value    |
        | pet_id | pet-002  |
      Then 操作失敗

  Rule: 會員距服務開始 <= 24h 不可自助修改預約

    Example: 會員在距服務開始 12h 時嘗試修改預約，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「待服務」，距服務開始為「12小時」
      When 使用者送出「修改預約」請求，appointment_id 為「appt-002」，帶入底下資料
        | field | value      |
        | date  | 2026-05-10 |
        | slot  | 14:00      |
      Then 操作失敗

  Rule: 櫃檯可不受 24h 限制修改預約，但須在服務開始前，並記錄操作人員

    Example: 櫃檯在距服務開始 6h 時協助修改預約成功
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「待服務」，距服務開始為「6小時」
      When 使用者送出「修改預約」請求，appointment_id 為「appt-002」，帶入底下資料
        | field | value      |
        | date  | 2026-05-10 |
        | slot  | 16:00      |
      Then 操作成功
      Then 預約「appt-002」的 date 為「2026-05-10」
      Then audit_log 有一筆對應「修改預約」的操作紀錄，操作人員為「櫃檯人員」

  Rule: 管理員可不受 24h 限制修改預約，但須在服務開始前，並記錄操作人員

    Example: 管理員在距服務開始 2h 時修改預約成功
      Given 使用者以「管理員」身份登入
      And 預約已存在，appointment_id 為「appt-003」，狀態為「待服務」，距服務開始為「2小時」
      When 使用者送出「修改預約」請求，appointment_id 為「appt-003」，帶入底下資料
        | field | value      |
        | date  | 2026-05-11 |
        | slot  | 10:00      |
      Then 操作成功
      Then audit_log 有一筆對應「修改預約」的操作紀錄，操作人員為「管理員」

  Rule: 服務進行中不可修改預約

    Example: 櫃檯在服務進行中嘗試修改預約，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-010」，狀態為「進行中」，距服務開始為「-1小時」
      When 使用者送出「修改預約」請求，appointment_id 為「appt-010」，帶入底下資料
        | field | value      |
        | date  | 2026-05-12 |
        | slot  | 15:00      |
      Then 操作失敗

  Rule: 修改預約時若新資源鎖定因並發衝突失敗，整筆修改回滾，舊鎖保留

    Example: 修改美容預約時，目標時段因並發被他人搶先鎖定，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-009」，狀態為「待服務」，booking_type 為「美容」，距服務開始為「48小時」
      And 「2026-05-20T10:00:00」時段在本次修改請求處理中途被其他預約鎖定
      When 使用者送出「修改預約」請求，appointment_id 為「appt-009」，帶入底下資料
        | field      | value               |
        | service_at | 2026-05-20T10:00:00 |
      Then 操作失敗
      Then 預約「appt-009」的 service_at 未變更

  Rule: 美容師不可修改預約

    Example: 美容師嘗試修改預約，操作失敗
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」，距服務開始為「48小時」
      When 使用者送出「修改預約」請求，appointment_id 為「appt-001」，帶入底下資料
        | field | value      |
        | date  | 2026-05-10 |
        | slot  | 14:00      |
      Then 操作失敗

  Rule: 所有修改預約操作須留存 audit_log

    Example: 會員修改預約後，audit_log 有對應紀錄
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-008」，狀態為「待服務」，booking_type 為「美容」，距服務開始為「48小時」
      When 使用者送出「修改預約」請求，appointment_id 為「appt-008」，帶入底下資料
        | field      | value               |
        | service_at | 2026-05-15T10:00:00 |
      Then 操作成功
      Then audit_log 有一筆對應「修改預約」的操作紀錄

  Rule: 「待客戶確認」狀態下，櫃檯 / 管理員可代客戶修改；修改成功後狀態自動推回「待服務」（FR-AD-07-A）

    Example: 櫃檯協助修改服務時段，預約自動推回「待服務」
      Given 預約 appt-010 因資源異動進入「待客戶確認」狀態
      When 櫃檯送出 PUT /appointments/appt-010/items/{itemId} 帶新 service_at
      Then 操作成功（HTTP 200）
      Then 預約 status 自動更新為「待服務」
      Then audit_log 的 after_json 含 "context":"after_pending_confirm"

    Example: 會員直接修改「待客戶確認」預約被拒
      Given 預約 appt-011 status = 待客戶確認，屬於 member01
      When member01 嘗試送出 PUT /appointments/appt-011/items/{itemId}
      Then 操作失敗（HTTP 403）

    Example: 「已完成」或「已取消」預約不可修改（沿用原規則）
      Given 預約 appt-012 status = 已完成
      When 任意角色送出 modify 請求
      Then 操作失敗，回傳「只有『待服務』或『待客戶確認』狀態的預約可修改」

  Rule: 取消單一服務項目採後付制，不涉退款，僅重算預估費用
  # 付款於服務完成後才結算，故取消「待服務」項目不產生 payment_records 退款列。
  # 回應以 removedItemPrice（被移除項目原價，僅供顯示）與 newEstimatedFee 表示，不得回傳 refund。

    Example: 取消多項目預約中的一項，重算費用且不退款
      Given 預約 appt-020 含兩個美容項目（價格 800 與 150），狀態為「待服務」
      When 櫃檯或會員送出 PUT /appointments/appt-020/items/{item-800}/cancel
      Then 操作成功
      Then 回應含 removedItemPrice 為「800」與 newEstimatedFee 為「150」
      Then 回應不含 refund 欄位
      Then 不產生任何 type=refund 的 payment_records
      Then 前端提示文字不宣稱退費

    Example: 取消最後一個未取消項目，整筆預約自動轉為已取消
      Given 預約 appt-021 僅含一個未取消的美容項目，狀態為「待服務」
      When 送出該項目的取消請求
      Then 操作成功
      Then 預約 appt-021 status 為「已取消」
