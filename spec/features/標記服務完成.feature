Feature: 標記服務完成
  美容師逐筆更新服務項目（appointment_service_items）的狀態；當預約的所有服務項目皆達到「已完成」，系統自動將預約狀態更新為「服務完成_待交付」，後續由櫃檯確認交付才變更為「已完成」。

  Rule: 美容師可將「待服務」的服務項目更新為「進行中」

    Example: 美容師成功將服務項目標記為進行中
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「待服務」
      And 服務項目「item-001」屬於「appt-001」，item_status 為「待服務」
      When 使用者送出「更新服務項目狀態」請求，item_id 為「item-001」，帶入底下資料
        | field       | value |
        | item_status | 進行中  |
      Then 操作成功
      Then 服務項目「item-001」的 item_status 為「進行中」

  Rule: 美容師可將「進行中」的服務項目更新為「已完成」

    Example: 美容師成功將服務項目標記為已完成
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「待服務」
      And 服務項目「item-002」屬於「appt-002」，item_status 為「進行中」
      When 使用者送出「更新服務項目狀態」請求，item_id 為「item-002」，帶入底下資料
        | field       | value |
        | item_status | 已完成  |
      Then 操作成功
      Then 服務項目「item-002」的 item_status 為「已完成」

  Rule: 所有服務項目皆達到「已完成」時，預約狀態自動更新為「服務完成_待交付」

    Example: 預約唯一的服務項目標記為已完成，預約狀態自動更新
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-003」，狀態為「待服務」
      And 預約「appt-003」只有一筆服務項目「item-003」，item_status 為「進行中」
      When 使用者送出「更新服務項目狀態」請求，item_id 為「item-003」，帶入底下資料
        | field       | value |
        | item_status | 已完成  |
      Then 操作成功
      Then 服務項目「item-003」的 item_status 為「已完成」
      Then 預約「appt-003」的 status 為「服務完成_待交付」

    Example: 預約有多筆服務項目，尚有未完成的項目，預約狀態不更新
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-004」，狀態為「待服務」
      And 預約「appt-004」有兩筆服務項目：「item-004a」item_status 為「進行中」，「item-004b」item_status 為「待服務」
      When 使用者送出「更新服務項目狀態」請求，item_id 為「item-004a」，帶入底下資料
        | field       | value |
        | item_status | 已完成  |
      Then 操作成功
      Then 服務項目「item-004a」的 item_status 為「已完成」
      Then 預約「appt-004」的 status 為「待服務」

  Rule: 非美容師不可更新服務項目狀態

    Example: 會員嘗試更新服務項目狀態，操作失敗
      Given 使用者以「會員」身份登入
      And 服務項目「item-005」的 item_status 為「待服務」
      When 使用者送出「更新服務項目狀態」請求，item_id 為「item-005」，帶入底下資料
        | field       | value |
        | item_status | 進行中  |
      Then 操作失敗

    Example: 櫃檯人員嘗試更新服務項目狀態，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 服務項目「item-005」的 item_status 為「待服務」
      When 使用者送出「更新服務項目狀態」請求，item_id 為「item-005」，帶入底下資料
        | field       | value |
        | item_status | 進行中  |
      Then 操作失敗
