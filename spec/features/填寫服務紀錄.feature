Feature: 填寫服務紀錄
  美容師可填寫服務紀錄；record_type 合法值：飲食活動環境 / 健康觀察 / 美容服務項目 / 美容前後照 / 一般備註

  Rule: 美容師可填寫旅宿照護紀錄（record_type：飲食活動環境 / 健康觀察）

    Example: 美容師成功填寫飲食活動環境紀錄
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」，服務類型為「旅宿」
      When 使用者送出「填寫服務紀錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field       | value        |
        | record_type | 飲食活動環境  |
        | diet_note   | 正常進食      |
        | activity    | 活動量正常    |
        | environment | 環境溫度適中  |
      Then 操作成功
      Then 服務紀錄的 record_type 為「飲食活動環境」

    Example: 美容師成功填寫健康觀察紀錄
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」，服務類型為「旅宿」
      When 使用者送出「填寫服務紀錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field       | value   |
        | record_type | 健康觀察 |
        | health      | 狀況良好 |
      Then 操作成功
      Then 服務紀錄的 record_type 為「健康觀察」

  Rule: 美容師可填寫美容服務紀錄（record_type：美容服務項目 / 美容前後照）

    Example: 美容師成功填寫美容服務項目紀錄
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「待服務」，服務類型為「美容」
      When 使用者送出「填寫服務紀錄」請求，appointment_id 為「appt-002」，帶入底下資料
        | field         | value      |
        | record_type   | 美容服務項目 |
        | service_items | 洗澡、剪毛  |
      Then 操作成功
      Then 服務紀錄的 record_type 為「美容服務項目」

    Example: 美容師成功填寫美容前後照紀錄
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「待服務」，服務類型為「美容」
      When 使用者送出「填寫服務紀錄」請求，appointment_id 為「appt-002」，帶入底下資料
        | field        | value      |
        | record_type  | 美容前後照  |
        | before_photo | before.jpg |
        | after_photo  | after.jpg  |
      Then 操作成功
      Then 服務紀錄的 record_type 為「美容前後照」

  Rule: 訪客與會員不可填寫服務紀錄

    Example: 會員嘗試填寫服務紀錄，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」
      When 使用者送出「填寫服務紀錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field     | value  |
        | diet_note | 正常進食  |
      Then 操作失敗

    Example: 訪客嘗試填寫服務紀錄，操作失敗
      Given 使用者未登入
      When 使用者送出「填寫服務紀錄」請求，appointment_id 為「appt-001」，帶入底下資料
        | field     | value  |
        | diet_note | 正常進食  |
      Then 操作失敗

  Rule: 若寵物有特殊需求，美容師須記錄每項特殊需求的達成狀態

    Example: 美容師成功記錄飲食特殊需求為已完成
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-005」，狀態為「待服務」
      And 預約對應寵物的 pet_special_needs 含「飲食」需求
      When 使用者送出「記錄特殊需求狀態」請求，appointment_id 為「appt-005」，帶入底下資料
        | field           | value  |
        | needs_category  | 飲食    |
        | status          | 已完成  |
      Then 操作成功
      Then 特殊需求狀態記錄的 needs_category 為「飲食」
      Then 特殊需求狀態記錄的 status 為「已完成」

    Example: 美容師記錄用藥特殊需求為未完成，須填寫說明
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-005」，狀態為「待服務」
      And 預約對應寵物的 pet_special_needs 含「用藥」需求
      When 使用者送出「記錄特殊需求狀態」請求，appointment_id 為「appt-005」，帶入底下資料
        | field           | value            |
        | needs_category  | 用藥              |
        | status          | 未完成_需說明      |
        | notes           | 寵物拒絕服藥，已告知 |
      Then 操作成功
      Then 特殊需求狀態記錄的 status 為「未完成_需說明」
      Then 特殊需求狀態記錄的 notes 不為空

    Example: 狀態填入「未完成_需說明」但未填說明，操作失敗
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-005」，狀態為「待服務」
      When 使用者送出「記錄特殊需求狀態」請求，appointment_id 為「appt-005」，帶入底下資料
        | field           | value       |
        | needs_category  | 用藥         |
        | status          | 未完成_需說明 |
        | notes           |             |
      Then 操作失敗

  Rule: 寵物特殊需求自動帶入服務頁，供美容師參考

    Example: 美容師開啟服務紀錄頁面，系統顯示寵物所有非空的特殊需求欄位
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-005」，狀態為「待服務」
      And 預約對應寵物的 pet_special_needs 含底下資料
        | field    | value        |
        | diet     | 需低敏飼料    |
        | medicine | 每日心臟藥一顆 |
        | behavior | 怕生、易咬人  |
      When 使用者開啟「appt-005」的服務紀錄填寫頁面
      Then 頁面以唯讀方式顯示 diet 為「需低敏飼料」
      Then 頁面以唯讀方式顯示 medicine 為「每日心臟藥一顆」
      Then 頁面以唯讀方式顯示 behavior 為「怕生、易咬人」
