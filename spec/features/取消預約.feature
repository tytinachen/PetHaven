Feature: 取消預約
  會員可在距服務開始 > 24h 時自助取消預約；櫃檯與管理員不受 24h 限制，但取消仍須在服務開始前；美容師不可。
  付款於服務完成後進行，取消預約不影響 payment_status（取消時預約仍為「待付款」，無需處理退款）。

  Rule: 會員距服務開始 > 24h 可取消預約

    Example: 會員在距服務開始 48h 時取消預約成功
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」，距服務開始為「48小時」
      When 使用者送出「取消預約」請求，appointment_id 為「appt-001」
      Then 操作成功
      Then 預約「appt-001」的 status 為「已取消」

  Rule: 會員距服務開始 <= 24h 不可自助取消預約

    Example: 會員在距服務開始 10h 時嘗試取消預約，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「待服務」，距服務開始為「10小時」
      When 使用者送出「取消預約」請求，appointment_id 為「appt-002」
      Then 操作失敗

  Rule: 櫃檯可不受 24h 限制取消預約，但須在服務開始前，並記錄操作人員

    Example: 櫃檯在距服務開始 5h 時協助取消預約成功
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「待服務」，距服務開始為「5小時」
      When 使用者送出「取消預約」請求，appointment_id 為「appt-002」
      Then 操作成功
      Then 預約「appt-002」的 status 為「已取消」
      Then audit_log 有一筆對應「取消預約」的操作紀錄，操作人員為「櫃檯人員」

  Rule: 管理員可不受 24h 限制取消預約，但須在服務開始前，並記錄操作人員

    Example: 管理員在距服務開始 1h 時取消預約成功
      Given 使用者以「管理員」身份登入
      And 預約已存在，appointment_id 為「appt-003」，狀態為「待服務」，距服務開始為「1小時」
      When 使用者送出「取消預約」請求，appointment_id 為「appt-003」
      Then 操作成功
      Then 預約「appt-003」的 status 為「已取消」
      Then audit_log 有一筆對應「取消預約」的操作紀錄，操作人員為「管理員」

  Rule: 服務進行中不可取消預約

    Example: 櫃檯在服務進行中嘗試取消預約，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-011」，狀態為「進行中」，距服務開始為「-1小時」
      When 使用者送出「取消預約」請求，appointment_id 為「appt-011」
      Then 操作失敗

  Rule: 美容師不可取消預約

    Example: 美容師嘗試取消預約，操作失敗
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」，距服務開始為「48小時」
      When 使用者送出「取消預約」請求，appointment_id 為「appt-001」
      Then 操作失敗

  Rule: 所有取消預約操作須留存 audit_log

    Example: 會員取消預約後，audit_log 有對應紀錄
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-004」，狀態為「待服務」，距服務開始為「48小時」
      When 使用者送出「取消預約」請求，appointment_id 為「appt-004」
      Then 操作成功
      Then audit_log 有一筆對應「取消預約」的操作紀錄
