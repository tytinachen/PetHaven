Feature: 會員註冊
  訪客可透過註冊表單建立會員帳號

  Rule: 註冊欄位須完整填寫（姓名、帳號、密碼、確認密碼、電話）

    Example: 訪客填寫完整資料成功註冊
      Given 使用者未登入
      When 使用者送出「會員註冊」請求，帶入底下資料
        | field            | value       |
        | name             | 陳宜菁       |
        | username         | chenyichun01    |
        | password         | Pass1234    |
        | confirm_password | Pass1234    |
        | phone            | 0912345678  |
      Then 操作成功
      Then 新會員帳號的 username 為「chenyichun01」

    Example: 訪客缺少姓名欄位，無法註冊
      Given 使用者未登入
      When 使用者送出「會員註冊」請求，帶入底下資料
        | field            | value       |
        | name             |             |
        | username         | chenyichun01    |
        | password         | Pass1234    |
        | confirm_password | Pass1234    |
        | phone            | 0912345678  |
      Then 操作失敗

  Rule: 帳號須為 4–20 字元英數字

    Example: 帳號少於 4 字元，無法註冊
      Given 使用者未登入
      When 使用者送出「會員註冊」請求，帶入底下資料
        | field            | value      |
        | name             | 陳宜菁      |
        | username         | ab1        |
        | password         | Pass1234   |
        | confirm_password | Pass1234   |
        | phone            | 0912345678 |
      Then 操作失敗

    Example: 帳號超過 20 字元，無法註冊
      Given 使用者未登入
      When 使用者送出「會員註冊」請求，帶入底下資料
        | field            | value                   |
        | name             | 陳宜菁                   |
        | username         | abcdefghij12345678901   |
        | password         | Pass1234                |
        | confirm_password | Pass1234                |
        | phone            | 0912345678              |
      Then 操作失敗

    Example: 帳號包含非英數字字元，無法註冊
      Given 使用者未登入
      When 使用者送出「會員註冊」請求，帶入底下資料
        | field            | value      |
        | name             | 陳宜菁      |
        | username         | wang_xm    |
        | password         | Pass1234   |
        | confirm_password | Pass1234   |
        | phone            | 0912345678 |
      Then 操作失敗

  Rule: 帳號須唯一，不可重複

    Example: 使用已存在帳號，無法註冊
      Given 使用者未登入
      And 帳號「existuser」已被使用
      When 使用者送出「會員註冊」請求，帶入底下資料
        | field            | value      |
        | name             | 林冠廷      |
        | username         | existuser  |
        | password         | Pass1234   |
        | confirm_password | Pass1234   |
        | phone            | 0987654321 |
      Then 操作失敗

  Rule: 密碼須至少 8 字元

    Example: 密碼少於 8 字元，無法註冊
      Given 使用者未登入
      When 使用者送出「會員註冊」請求，帶入底下資料
        | field            | value      |
        | name             | 陳宜菁      |
        | username         | chenyichun02   |
        | password         | Pass123    |
        | confirm_password | Pass123    |
        | phone            | 0912345678 |
      Then 操作失敗

  Rule: 確認密碼須與密碼一致

    Example: 確認密碼與密碼不符，無法註冊
      Given 使用者未登入
      When 使用者送出「會員註冊」請求，帶入底下資料
        | field            | value      |
        | name             | 陳宜菁      |
        | username         | chenyichun03   |
        | password         | Pass1234   |
        | confirm_password | Pass5678   |
        | phone            | 0912345678 |
      Then 操作失敗

  Rule: 電話須為台灣手機格式（09開頭，共10碼）

    Example: 電話格式不符，無法註冊
      Given 使用者未登入
      When 使用者送出「會員註冊」請求，帶入底下資料
        | field            | value      |
        | name             | 陳宜菁      |
        | username         | chenyichun04   |
        | password         | Pass1234   |
        | confirm_password | Pass1234   |
        | phone            | 0812345678 |
      Then 操作失敗

  Rule: 電話不可重複綁定不同帳號

    Example: 使用已被綁定的電話，無法註冊
      Given 使用者未登入
      And 電話「0912345678」已被其他帳號綁定
      When 使用者送出「會員註冊」請求，帶入底下資料
        | field            | value      |
        | name             | 黃子晴      |
        | username         | chenhh01   |
        | password         | Pass1234   |
        | confirm_password | Pass1234   |
        | phone            | 0912345678 |
      Then 操作失敗
