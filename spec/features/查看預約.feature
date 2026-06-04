Feature: 查看預約
  會員可查看自己的未來預約、歷史紀錄與預計費用；櫃檯人員與管理員可查看所有預約

  Rule: 會員「管理預約」分頁只顯示進行中（排除「已完成且已付款」與「已取消」）
  # 對應 GET /appointments?type=upcoming；顯示尚未交付或未付款者。

    Example: 會員查看管理預約清單，回傳待服務的預約
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」，屬於該會員
      When 使用者送出「查看管理預約」請求（type=upcoming）
      Then 操作成功
      Then 回傳清單包含 appointment_id 為「appt-001」的預約

    Example: 已完成且已付款的預約不出現在管理預約分頁
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-090」，狀態為「已完成」，payment_status 為「已付款」，屬於該會員
      When 使用者送出「查看管理預約」請求（type=upcoming）
      Then 回傳清單不包含 appointment_id 為「appt-090」的預約

  Rule: 會員「歷史紀錄」分頁顯示「已完成且已付款」或「已取消」
  # 對應 GET /appointments?type=history；與管理預約分頁互補不重疊。

    Example: 會員查看歷史紀錄，回傳已完成且已付款的預約
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-100」，狀態為「已完成」，payment_status 為「已付款」，屬於該會員
      When 使用者送出「查看歷史紀錄」請求（type=history）
      Then 操作成功
      Then 回傳清單包含 appointment_id 為「appt-100」的預約

  Rule: 會員可查看預約的預計費用

    Example: 會員查看特定預約的預計費用
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」，屬於該會員
      When 使用者送出「查看預約詳細」請求，appointment_id 為「appt-001」
      Then 操作成功
      Then 預約「appt-001」的 estimated_fee 不為空

  Rule: 會員不可查看他人的預約

    Example: 會員嘗試查看他人預約詳細，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-other」，屬於其他會員
      When 使用者送出「查看預約詳細」請求，appointment_id 為「appt-other」
      Then 操作失敗

  Rule: 櫃檯人員與管理員可查看所有預約

    Example: 櫃檯人員查看所有預約清單成功
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，屬於會員「user-010」
      When 使用者送出「查看所有預約」請求
      Then 操作成功
      Then 回傳清單包含 appointment_id 為「appt-001」的預約

    Example: 管理員查看單筆預約詳細成功
      Given 使用者以「管理員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，屬於會員「user-010」
      When 使用者送出「查看預約詳細」請求，appointment_id 為「appt-001」
      Then 操作成功
      Then 回傳預約 appointment_id 為「appt-001」的詳細資料
