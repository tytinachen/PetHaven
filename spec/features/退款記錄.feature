Feature: 退款記錄
  櫃檯人員可處理退款的系統記錄；管理員可查看。退款須在付款完成後進行，僅限付款狀態為「已付款」時操作。

  Rule: 退款僅限付款狀態為「已付款」時才可建立

    Example: 付款狀態為「已付款」，成功建立退款記錄
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，付款狀態為「已付款」，已付金額為「1200」
      When 使用者送出「新增退款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field           | value |
        | amount          | 1200  |
        | method   | 現金   |
      Then 操作成功

    Example: 付款狀態為「待付款」時嘗試建立退款記錄，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-010」，付款狀態為「待付款」
      When 使用者送出「新增退款記錄」請求，appointment_id 為「appt-010」，帶入底下資料
        | field           | value |
        | amount          | 500   |
        | method   | 現金   |
      Then 操作失敗

  Rule: 退款金額須為正整數且不可為 0

    Example: 退款金額為 0，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，付款狀態為「已付款」，已付金額為「1200」
      When 使用者送出「新增退款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field           | value |
        | amount          | 0     |
        | method   | 現金   |
      Then 操作失敗

    Example: 退款金額為負數，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，付款狀態為「已付款」，已付金額為「1200」
      When 使用者送出「新增退款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field           | value |
        | amount          | -100  |
        | method   | 現金   |
      Then 操作失敗

  Rule: 退款金額不可超過原付款金額

    Example: 退款金額超過原付款金額，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，付款狀態為「已付款」，已付金額為「1200」
      When 使用者送出「新增退款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field           | value |
        | amount          | 1500  |
        | method   | 現金   |
      Then 操作失敗

    Example: 退款金額等於原付款金額，操作成功
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，付款狀態為「已付款」，已付金額為「1200」
      When 使用者送出「新增退款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field           | value |
        | amount          | 1200  |
        | method   | 現金   |
      Then 操作成功
      Then 退款記錄的 amount 為「1200」
      Then 預約「appt-001」的 payment_status 為「已退款」

  Rule: 不可重複退款

    Example: 付款狀態已為「已退款」時再次退款，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-002」，付款狀態為「已退款」，已付金額為「1200」
      When 使用者送出「新增退款記錄」請求，appointment_id 為「appt-002」，帶入底下資料
        | field           | value |
        | amount          | 1200  |
        | method   | 現金   |
      Then 操作失敗

  Rule: 所有退款操作須留存 audit_log

    Example: 退款記錄建立後，audit_log 有對應紀錄
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-003」，付款狀態為「已付款」，已付金額為「800」
      When 使用者送出「新增退款記錄」請求，appointment_id 為「appt-003」，帶入底下資料
        | field           | value |
        | amount          | 800   |
        | method   | 現金   |
      Then 操作成功
      Then audit_log 有一筆對應「退款」的操作紀錄

  Rule: 非櫃檯人員不可建立退款記錄

    Example: 會員嘗試建立退款記錄，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，付款狀態為「已付款」，已付金額為「1200」
      When 使用者送出「新增退款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field           | value |
        | amount          | 1200  |
        | method   | 現金   |
      Then 操作失敗
