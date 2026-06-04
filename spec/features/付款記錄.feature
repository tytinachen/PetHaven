Feature: 付款記錄
  櫃檯人員可處理付款的系統記錄；管理員可查看。付款須在服務完成後進行，僅限預約狀態為「服務完成_待交付」或「已完成」時操作。

  Rule: 付款僅限預約狀態為「服務完成_待交付」或「已完成」時才可建立

    Example: 預約狀態為「服務完成_待交付」，成功建立付款記錄
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「服務完成_待交付」
      When 使用者送出「新增付款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field          | value |
        | amount         | 1200  |
        | method | 現金   |
      Then 操作成功

    Example: 預約狀態為「待服務」時嘗試建立付款記錄，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「待服務」
      When 使用者送出「新增付款記錄」請求，appointment_id 為「appt-002」，帶入底下資料
        | field          | value |
        | amount         | 1200  |
        | method | 現金   |
      Then 操作失敗

  Rule: 付款金額須為正整數且不可為 0

    Example: 付款金額為正整數，成功新增付款記錄
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「服務完成_待交付」
      When 使用者送出「新增付款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field          | value |
        | amount         | 1200  |
        | method | 現金   |
      Then 操作成功
      Then 付款記錄的 amount 為「1200」
      Then 付款記錄的 payment_status 為「已付款」

    Example: 付款金額為 0，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「服務完成_待交付」
      When 使用者送出「新增付款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field          | value |
        | amount         | 0     |
        | method | 現金   |
      Then 操作失敗

    Example: 付款金額為負數，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「服務完成_待交付」
      When 使用者送出「新增付款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field          | value |
        | amount         | -500  |
        | method | 現金   |
      Then 操作失敗

  Rule: 系統自動計算應付金額並記錄付款時間

    Example: 建立付款記錄時系統自動帶入預計費用並記錄付款時間
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-010」，狀態為「服務完成_待交付」
      And 預約「appt-010」的 estimated_fee 為「1500」
      When 使用者送出「新增付款記錄」請求，appointment_id 為「appt-010」，帶入底下資料
        | field          | value |
        | amount         | 1500  |
        | method | 現金   |
      Then 操作成功
      Then 付款記錄的 amount 為「1500」
      Then 付款記錄的 paid_at 不為空

  Rule: 所有付款操作須留存 audit_log

    Example: 付款記錄建立後，audit_log 有對應紀錄
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「服務完成_待交付」
      When 使用者送出「新增付款記錄」請求，appointment_id 為「appt-002」，帶入底下資料
        | field          | value |
        | amount         | 800   |
        | method | 現金   |
      Then 操作成功
      Then audit_log 有一筆對應「付款」的操作紀錄

  Rule: 非櫃檯人員不可建立付款記錄

    Example: 會員嘗試建立付款記錄，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「服務完成_待交付」
      When 使用者送出「新增付款記錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field          | value |
        | amount         | 1200  |
        | method | 現金   |
      Then 操作失敗
