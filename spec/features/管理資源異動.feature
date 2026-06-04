Feature: 管理資源異動 / 公休（FR-AD-07）
  系統管理員可建立場館公休、房間維修、美容師請假等臨時資源異動；異動生效時，後續建立預約會自動排除受影響的房間或美容師。
  資料表 resource_closures 以 (target_kind, target_id) 表達異動對象，target_kind='all' 代表整館公休。

  Rule: 僅管理員可建立、修改、解除資源異動

    Example: 管理員成功建立場館公休
      Given 使用者以「管理員」身份登入
      When 使用者送出「建立資源異動」請求，帶入底下資料
        | field        | value      |
        | closure_type | 場館公休   |
        | target_kind  | all        |
        | start_at     | 1735689600000 |
        | end_at       | 1735776000000 |
        | reason       | 年度大掃除 |
      Then 操作成功
      Then 回應的 closureId 大於 0

    Example: 櫃檯人員嘗試建立資源異動，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      When 使用者送出「建立資源異動」請求
      Then 操作失敗（HTTP 403）

  Rule: 表單日期 / 時段欄位提供連動限制以避免無效輸入

    Example: 點擊「開始日期」欄位即彈出原生日曆
      Given 管理員開啟「新增異動」表單
      When 使用者以滑鼠按下「開始日期」輸入框
      Then 原生日曆 picker 彈出（透過 showPicker API）

    Example: 結束日期不可早於開始日期
      Given 管理員已選開始日期 2026-06-10
      When 使用者開啟結束日期的日曆
      Then 6/9 之前的日期皆無法選取（input.min 屬性為 2026-06-10）

    Example: 開始日期推後時，結束日期自動同步
      Given 管理員已選開始日期 2026-06-05、結束日期 2026-06-08
      When 使用者把開始日期改為 2026-06-10
      Then 結束日期自動更新為 2026-06-10

    Example: 同一天時，結束時段下拉中不合理選項自動 disabled
      Given 管理員已選開始日期 2026-06-10、開始時段「下午（13:00 起）」
      And 結束日期 2026-06-10
      When 使用者開啟結束時段下拉
      Then 「上午（12:00 止）」選項 disabled
      Then 「下午（18:00 止）」「整日（18:00 止）」可選

    Example: 跨日不限制結束時段（合法區間是跨日）
      Given 開始日期 2026-06-10、開始時段「下午（13:00 起）」、結束日期 2026-06-12
      When 使用者開啟結束時段下拉
      Then 所有選項皆可選（不是同一天）

    Example: 同一天 + 自訂結束時間：picker min 動態 = 開始時刻
      Given 開始時段「自訂時間 10:00」、同一天結束
      And 結束時段選「自訂時間」
      Then time picker 的 min 屬性為 10:00；提示文字顯示「可填 10:00–18:00」

  Rule: target_kind 須與 closure_type 對應

    Example: 房間維修必須指定 target_id
      Given 使用者以「管理員」身份登入
      When 使用者送出「建立資源異動」請求，target_kind 為 lodging_room 且未帶 target_id
      Then 操作失敗，回應「請指定 target_id」

    Example: 場館公休不可帶 target_id
      Given 使用者以「管理員」身份登入
      When 使用者送出「建立資源異動」請求，target_kind 為 all 且帶 target_id
      Then 操作失敗，回應「場館公休不需指定 target_id」

  Rule: 建立異動是兩步驟流程（試算 → 確認），不阻擋而是把衝突預約推到「待客戶確認」

    Example: 管理員試算（dry_run）查看受影響預約
      Given 使用者以「管理員」身份登入
      And 房間「貓房A-1」在 2026-10-01 10:00 ~ 2026-10-03 10:00 已有「待服務」預約
      When 使用者送出「建立資源異動」請求並帶 dry_run=true，房間維修「貓房A-1」於 2026-10-02 00:00 ~ 2026-10-04 00:00
      Then 操作成功（HTTP 200）
      Then 回應包含 conflictCount、autoReassigned、needManual 統計
      Then 回應 affectedAppointments 含每筆預約的 appointmentNo、memberName、memberPhone、是否可自動改派

    Example: 管理員確認執行：可自動改派的預約由系統換房 / 換美容師
      Given 上述試算情境，且 needManual=0、autoReassigned=1
      When 使用者送出相同請求但不帶 dry_run（或 dry_run=false）
      Then 操作成功（HTTP 201），回傳 closureId
      Then 衝突預約的房間 lock 自動指向同房型其他可用房
      Then 衝突預約 status 變為「待客戶確認」，confirm_required_reason 記錄改派原因
      Then reassignment_snapshot 含前後資源 id 對照

    Example: 場館公休無法自動改派，受影響預約一律推到「待客戶確認」
      Given 使用者以「管理員」身份登入
      And 系統內有 3 筆「待服務」預約落在 2026-12-31 全日
      When 使用者建立場館公休覆蓋 2026-12-31 全日
      Then 操作成功
      Then 3 筆預約全部 status = 待客戶確認，autoReassigned=0、needManual=3

  Rule: 生效中的異動會即時影響後續建立預約

    Example: 房間維修期間，會員無法預約該房間
      Given 房間「貓房A-1」在 2026-10-05 00:00 ~ 2026-10-10 00:00 處於「房間維修」異動中
      And 使用者以「會員」身份登入
      When 使用者送出旅宿預約請求，check_in 2026-10-06、check_out 2026-10-08
      Then 系統不分配「貓房A-1」（若無其他可用房間則回 409 「旅宿資源在該時段無可用房間（或場館公休 / 維修中）」）

    Example: 美容師請假期間，會員無法預約該美容師
      Given 美容師「groomer01」在 2026-10-15 全日為「美容師請假」
      And 使用者以「會員」身份登入
      When 使用者送出美容預約請求並指定 groomer01 於 2026-10-15 10:00
      Then 操作失敗（HTTP 409）「該時段為公休或美容師請假」

  Rule: 解除異動採軟刪除並寫入稽核

    Example: 管理員解除既有異動
      Given 使用者以「管理員」身份登入
      And 資源異動 #5 仍生效中
      When 使用者送出「解除資源異動 #5」請求
      Then 操作成功
      Then 異動 #5 的 cancelled_at 不為空
      Then audit_logs 多一筆「解除資源異動」紀錄

  Rule: 已解除的異動不可再修改

    Example: 管理員嘗試修改已解除的異動
      Given 資源異動 #5 已於上一步被解除
      When 使用者送出「修改資源異動 #5」請求
      Then 操作失敗，回應「已解除的異動不可修改」
