Feature: 首次改密碼
  內部員工首次登入時必須完成改密碼流程，方可進入系統

  Rule: 新密碼不得與預設密碼相同

    Example: 新密碼與預設密碼相同，改密碼失敗
      Given 帳號「newstaff01」的 is_first_login 為「true」
      And 使用者已通過首次登入驗證，停留在「首次改密碼介面」
      When 使用者送出「首次改密碼」請求，帶入底下資料
        | field            | value        |
        | new_password     | DefaultPass1 |
        | confirm_password | DefaultPass1 |
      Then 操作失敗

  Rule: 新密碼須至少 8 字元

    Example: 新密碼少於 8 字元，改密碼失敗
      Given 帳號「newstaff01」的 is_first_login 為「true」
      And 使用者已通過首次登入驗證，停留在「首次改密碼介面」
      When 使用者送出「首次改密碼」請求，帶入底下資料
        | field            | value    |
        | new_password     | New123   |
        | confirm_password | New123   |
      Then 操作失敗

  Rule: 確認密碼須與新密碼一致

    Example: 確認密碼與新密碼不符，改密碼失敗
      Given 帳號「newstaff01」的 is_first_login 為「true」
      And 使用者已通過首次登入驗證，停留在「首次改密碼介面」
      When 使用者送出「首次改密碼」請求，帶入底下資料
        | field            | value     |
        | new_password     | NewPass01 |
        | confirm_password | NewPass02 |
      Then 操作失敗

  Rule: 成功改密碼後 is_first_login 更新為 false，並導向對應介面

    Example: 員工以合法新密碼完成首次改密碼
      Given 帳號「newstaff01」的 is_first_login 為「true」
      And 使用者已通過首次登入驗證，停留在「首次改密碼介面」
      When 使用者送出「首次改密碼」請求，帶入底下資料
        | field            | value     |
        | new_password     | NewPass01 |
        | confirm_password | NewPass01 |
      Then 操作成功
      Then 帳號「newstaff01」的 is_first_login 為「false」
