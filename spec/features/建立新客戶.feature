Feature: 建立新客戶
  櫃檯人員可快速建立新客戶，至少須提供手機號碼；建立後的客戶帳號狀態為「未啟用」，尚無帳號名稱與密碼，客戶須以手機號碼完成首次帳號設定後帳號才會變為「啟用」，方可登入

  Rule: 建立新客戶至少須提供手機號碼

    Example: 櫃檯提供手機號碼成功建立新客戶
      Given 使用者以「櫃檯人員」身份登入
      When 使用者送出「建立新客戶」請求，帶入底下資料
        | field | value      |
        | phone | 0933111222 |
      Then 操作成功
      Then 新客戶的 phone 為「0933111222」

    Example: 未提供手機號碼，無法建立新客戶
      Given 使用者以「櫃檯人員」身份登入
      When 使用者送出「建立新客戶」請求，帶入底下資料
        | field | value |
        | phone |       |
      Then 操作失敗

  Rule: 手機號碼須為台灣手機格式（09開頭，共10碼）

    Example: 手機號碼格式不符，無法建立新客戶
      Given 使用者以「櫃檯人員」身份登入
      When 使用者送出「建立新客戶」請求，帶入底下資料
        | field | value     |
        | phone | 023456789 |
      Then 操作失敗

  Rule: 電話不可重複綁定不同帳號

    Example: 電話已被其他帳號使用，無法建立新客戶
      Given 使用者以「櫃檯人員」身份登入
      And 電話「0933111222」已被其他帳號綁定
      When 使用者送出「建立新客戶」請求，帶入底下資料
        | field | value      |
        | phone | 0933111222 |
      Then 操作失敗

  Rule: 由櫃檯建立的客戶須以手機號碼完成首次帳號設定後才可登入

    Example: 客戶以建立時的手機號碼完成首次帳號設定
      Given 使用者未登入
      And 帳號以手機號碼「0933111222」由櫃檯建立，account 為空、password_hash 為空、account_status 為「未啟用」
      When 使用者送出「首次帳號設定」請求，帶入底下資料
        | field            | value      |
        | phone            | 0933111222 |
        | username         | wang001    |
        | password         | Pass1234   |
        | confirm_password | Pass1234   |
      Then 操作成功
      Then 帳號的 username 為「wang001」
      Then 帳號的 account_status 為「啟用」

    Example: 手機號碼不存在於系統，首次帳號設定失敗
      Given 使用者未登入
      When 使用者送出「首次帳號設定」請求，帶入底下資料
        | field            | value      |
        | phone            | 0900000000 |
        | username         | unknown01  |
        | password         | Pass1234   |
        | confirm_password | Pass1234   |
      Then 操作失敗

    Example: 帳號已完成設定（account_status 為「啟用」），不可再次執行首次帳號設定
      Given 使用者未登入
      And 帳號以手機號碼「0933111222」由櫃檯建立，account 為「wang001」、account_status 為「啟用」（已完成設定）
      When 使用者送出「首次帳號設定」請求，帶入底下資料
        | field            | value      |
        | phone            | 0933111222 |
        | username         | wang002    |
        | password         | Pass1234   |
        | confirm_password | Pass1234   |
      Then 操作失敗

    Example: username 格式不符（含非英數字字元），首次帳號設定失敗
      Given 使用者未登入
      And 帳號以手機號碼「0933111222」由櫃檯建立，account 為空、password_hash 為空、account_status 為「未啟用」
      When 使用者送出「首次帳號設定」請求，帶入底下資料
        | field            | value      |
        | phone            | 0933111222 |
        | username         | wang_001   |
        | password         | Pass1234   |
        | confirm_password | Pass1234   |
      Then 操作失敗

    Example: 密碼少於 8 字元，首次帳號設定失敗
      Given 使用者未登入
      And 帳號以手機號碼「0933111222」由櫃檯建立，account 為空、password_hash 為空、account_status 為「未啟用」
      When 使用者送出「首次帳號設定」請求，帶入底下資料
        | field            | value      |
        | phone            | 0933111222 |
        | username         | wang001    |
        | password         | Pass123    |
        | confirm_password | Pass123    |
      Then 操作失敗

    Example: 確認密碼與密碼不一致，首次帳號設定失敗
      Given 使用者未登入
      And 帳號以手機號碼「0933111222」由櫃檯建立，account 為空、password_hash 為空、account_status 為「未啟用」
      When 使用者送出「首次帳號設定」請求，帶入底下資料
        | field            | value      |
        | phone            | 0933111222 |
        | username         | wang001    |
        | password         | Pass1234   |
        | confirm_password | Pass5678   |
      Then 操作失敗

  Rule: 非櫃檯人員不可建立新客戶

    Example: 會員嘗試建立新客戶，操作失敗
      Given 使用者以「會員」身份登入
      When 使用者送出「建立新客戶」請求，帶入底下資料
        | field | value      |
        | phone | 0944333444 |
      Then 操作失敗
