Feature: 忘記密碼
  密碼重設採人工核驗流程：使用者聯繫門市，由櫃檯人員確認身份後在系統中解鎖該帳號的重設權限，使用者再憑綁定電話完成密碼重設。

  Rule: 電話須為帳號已綁定的號碼

    Example: 輸入已綁定帳號的電話，系統確認帳號存在
      Given 使用者未登入
      When 使用者送出「忘記密碼」請求，帶入底下資料
        | field | value      |
        | phone | 0912345678 |
      Then 操作成功

    Example: 輸入未綁定任何帳號的電話，無法進入重設流程
      Given 使用者未登入
      When 使用者送出「忘記密碼」請求，帶入底下資料
        | field | value      |
        | phone | 0999999999 |
      Then 操作失敗

  Rule: 重設密碼前須由櫃檯人員在系統中解鎖重設權限

    Example: 使用者在未取得櫃檯解鎖的情況下嘗試重設密碼，操作失敗
      Given 使用者未登入
      And 帳號「0912345678」綁定之帳號尚未被櫃檯解鎖重設權限
      When 使用者送出「重設密碼」請求，帶入底下資料
        | field            | value     |
        | phone            | 0912345678 |
        | new_password     | NewPass01 |
        | confirm_password | NewPass01 |
      Then 操作失敗

    Example: 櫃檯解鎖重設權限後，使用者可完成密碼重設
      Given 使用者未登入
      And 帳號「0912345678」綁定之帳號已由櫃檯解鎖重設權限
      When 使用者送出「重設密碼」請求，帶入底下資料
        | field            | value      |
        | phone            | 0912345678 |
        | new_password     | NewPass01  |
        | confirm_password | NewPass01  |
      Then 操作成功

  Rule: 新密碼須至少 8 字元

    Example: 重設密碼時新密碼少於 8 字元，操作失敗
      Given 使用者未登入
      And 使用者已通過電話驗證，停留在「重設密碼介面」
      When 使用者送出「重設密碼」請求，帶入底下資料
        | field            | value   |
        | new_password     | Abc123  |
        | confirm_password | Abc123  |
      Then 操作失敗

  Rule: 確認密碼須與新密碼一致

    Example: 確認密碼與新密碼不符，操作失敗
      Given 使用者未登入
      And 使用者已通過電話驗證，停留在「重設密碼介面」
      When 使用者送出「重設密碼」請求，帶入底下資料
        | field            | value     |
        | new_password     | NewPass01 |
        | confirm_password | NewPass02 |
      Then 操作失敗

  Rule: 密碼重設成功後帳號密碼更新

    Example: 合法重設密碼成功
      Given 使用者未登入
      And 使用者已通過電話驗證，停留在「重設密碼介面」
      When 使用者送出「重設密碼」請求，帶入底下資料
        | field            | value     |
        | new_password     | NewPass01 |
        | confirm_password | NewPass01 |
      Then 操作成功
