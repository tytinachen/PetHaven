Feature: 預約草稿暫存
  同次登入中，未送出的預約資料需保留於 session，切頁返回後可恢復草稿

  Rule: 未送出的預約資料在同次登入 session 中保留

    Example: 會員填寫預約資料後切頁，返回後草稿仍存在
      Given 使用者以「會員」身份登入
      And 使用者已在預約表單填入底下資料但尚未送出
        | field        | value      |
        | service_type | 美容        |
        | pet_id       | pet-001    |
        | date         | 2026-05-01 |
        | slot         | 10:00      |
      When 使用者離開預約頁面後返回預約頁面
      Then 預約草稿的 service_type 為「美容」
      Then 預約草稿的 pet_id 為「pet-001」
      Then 預約草稿的 date 為「2026-05-01」
      Then 預約草稿的 slot 為「10:00」

  Rule: 預約草稿在 session 結束後不保留

    Example: 會員登出後再次登入，草稿不存在
      Given 使用者以「會員」身份登入
      And 使用者已在預約表單填入底下資料但尚未送出
        | field        | value      |
        | service_type | 美容        |
        | pet_id       | pet-001    |
        | date         | 2026-05-01 |
        | slot         | 10:00      |
      And 使用者已登出
      When 使用者重新以「會員」身份登入後進入預約頁面
      Then 預約草稿為空

    Example: Session 逾時後再次登入，草稿不存在
      Given 使用者以「會員」身份登入
      And 使用者已在預約表單填入底下資料但尚未送出
        | field        | value      |
        | service_type | 美容        |
        | pet_id       | pet-001    |
        | date         | 2026-05-01 |
        | slot         | 10:00      |
      And 使用者的 session 已因逾時自動失效
      When 使用者重新以「會員」身份登入後進入預約頁面
      Then 預約草稿為空
