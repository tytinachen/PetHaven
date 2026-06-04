Feature: 登入
  所有角色使用同一登入入口，登入成功後依 role 導向對應介面

  Rule: 帳號密碼正確，登入成功後依角色導向對應介面

    Example: 會員登入成功，導向會員介面
      Given 使用者未登入
      When 使用者送出「登入」請求，帶入底下資料
        | field    | value      |
        | username | member01   |
        | password | Pass1234   |
      Then 操作成功
      Then 使用者被導向「會員介面」

    Example: 櫃檯人員登入成功，導向櫃檯介面
      Given 使用者未登入
      When 使用者送出「登入」請求，帶入底下資料
        | field    | value        |
        | username | frontdesk01  |
        | password | Pass1234     |
      Then 操作成功
      Then 使用者被導向「櫃檯介面」

    Example: 美容師登入成功，導向美容師介面
      Given 使用者未登入
      When 使用者送出「登入」請求，帶入底下資料
        | field    | value      |
        | username | groomer01  |
        | password | Pass1234   |
      Then 操作成功
      Then 使用者被導向「美容師介面」

    Example: 管理員登入成功，導向管理員介面
      Given 使用者未登入
      When 使用者送出「登入」請求，帶入底下資料
        | field    | value    |
        | username | admin01  |
        | password | Pass1234 |
      Then 操作成功
      Then 使用者被導向「管理員介面」

  Rule: 帳號或密碼錯誤，登入失敗

    Example: 密碼錯誤，無法登入
      Given 使用者未登入
      When 使用者送出「登入」請求，帶入底下資料
        | field    | value       |
        | username | member01    |
        | password | WrongPass   |
      Then 操作失敗

    Example: 帳號不存在，無法登入
      Given 使用者未登入
      When 使用者送出「登入」請求，帶入底下資料
        | field    | value        |
        | username | noexist99    |
        | password | Pass1234     |
      Then 操作失敗

  Rule: 帳號或密碼尚未設定的帳號禁止登入

    Example: 由櫃檯建立但尚未設定帳號密碼的客戶嘗試登入，操作失敗
      Given 使用者未登入
      And 帳號「0912345678」的 account 為空、password_hash 為空
      When 使用者送出「登入」請求，帶入底下資料
        | field    | value      |
        | username | 0912345678 |
        | password | Pass1234   |
      Then 操作失敗

  Rule: 停用帳號禁止登入

    Example: 帳號已停用，無法登入
      Given 使用者未登入
      And 帳號「disabled01」的狀態為「停用」
      When 使用者送出「登入」請求，帶入底下資料
        | field    | value       |
        | username | disabled01  |
        | password | Pass1234    |
      Then 操作失敗

  Rule: 內部員工首次登入（is_first_login = true）必須先完成改密碼，否則不得進入系統

    Example: 首次登入員工未改密碼，不得進入系統
      Given 使用者未登入
      And 帳號「newstaff01」的 is_first_login 為「true」
      When 使用者送出「登入」請求，帶入底下資料
        | field    | value        |
        | username | newstaff01   |
        | password | DefaultPass1 |
      Then 使用者被導向「首次改密碼介面」
