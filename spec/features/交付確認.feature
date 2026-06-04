Feature: 交付確認
  櫃檯人員可確認交付，將狀態從「服務完成_待交付」更新為「已完成」

  Rule: 只有狀態為「服務完成_待交付」的預約可進行交付確認

    Example: 櫃檯確認交付，預約狀態更新為「已完成」
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「服務完成_待交付」
      When 使用者送出「交付確認」請求，appointment_id 為「appt-001」
      Then 操作成功
      Then 預約「appt-001」的 status 為「已完成」

    Example: 預約狀態為「待服務」時嘗試交付確認，操作失敗
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-002」，狀態為「待服務」
      When 使用者送出「交付確認」請求，appointment_id 為「appt-002」
      Then 操作失敗

  Rule: 若預約有狀態為「未完成_需說明」的特殊需求記錄，交付時系統提示櫃檯確認

    Example: 預約有特殊需求狀態為「未完成_需說明」，交付確認時系統提示
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-003」，狀態為「服務完成_待交付」
      And 預約「appt-003」在 appointment_special_needs_statuses 中有 status 為「未完成_需說明」的記錄
      When 使用者送出「交付確認」請求，appointment_id 為「appt-003」
      Then 操作成功
      Then 預約「appt-003」的 status 為「已完成」
      Then 系統顯示特殊需求未完成的提示訊息與說明內容

    Example: 預約所有特殊需求狀態皆為「已完成」，交付確認無提示
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-004」，狀態為「服務完成_待交付」
      And 預約「appt-004」在 appointment_special_needs_statuses 中所有記錄的 status 皆為「已完成」
      When 使用者送出「交付確認」請求，appointment_id 為「appt-004」
      Then 操作成功
      Then 預約「appt-004」的 status 為「已完成」

  Rule: 交付確認後開放會員提交評價（status 為「已完成」且 reviews 表中無對應記錄即可評價）

    Example: 預約狀態變為「已完成」且尚無評價記錄，會員可提交評價
      Given 使用者以「櫃檯人員」身份登入
      And 預約已存在，appointment_id 為「appt-004」，狀態為「服務完成_待交付」
      And 「appt-004」在 reviews 表中無對應記錄
      When 使用者送出「交付確認」請求，appointment_id 為「appt-004」
      Then 操作成功
      Then 預約「appt-004」的 status 為「已完成」

  Rule: 非櫃檯人員不可執行交付確認

    Example: 美容師嘗試執行交付確認，操作失敗
      Given 使用者以「美容師」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「服務完成_待交付」
      When 使用者送出「交付確認」請求，appointment_id 為「appt-001」
      Then 操作失敗

    Example: 會員嘗試執行交付確認，操作失敗
      Given 使用者以「會員」身份登入
      And 預約已存在，appointment_id 為「appt-001」，狀態為「服務完成_待交付」
      When 使用者送出「交付確認」請求，appointment_id 為「appt-001」
      Then 操作失敗
