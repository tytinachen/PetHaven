//! 寵物視覺輔助：根據 pet_type 與 breed 對應到本地 icon 圖片。
//! 圖片放在 frontend/images/breeds/，檔名為 `<type>-<breed-slug>.jpg`，缺品種時 fallback 到該類型預設。

/// 給定 pet_type 與 breed，回傳 icon 路徑（前綴為 `/images/breeds/`）。
/// 找不到品種對應時 fallback 到 pet_type 預設圖；類型也未知時回傳「貓」預設。
pub fn breed_image(pet_type: &str, breed: &str) -> &'static str {
    match (pet_type, breed) {
        // 狗
        ("狗", "柯基犬")    => "/images/breeds/dog-corgi.jpg",
        ("狗", "博美犬")    => "/images/breeds/dog-pomeranian.jpg",
        ("狗", "黃金獵犬")  => "/images/breeds/dog-golden.jpg",
        ("狗", "貴賓犬")    => "/images/breeds/dog-poodle.jpg",
        ("狗", "比熊犬")    => "/images/breeds/dog-bichon.jpg",
        ("狗", "柴犬")      => "/images/breeds/dog-shiba.jpg",
        ("狗", _)           => "/images/breeds/dog.jpg",
        // 貓
        ("貓", "蘇格蘭摺耳貓") => "/images/breeds/cat-scottish-fold.jpg",
        ("貓", "英國短毛貓")   => "/images/breeds/cat-british-shorthair.jpg",
        ("貓", "布偶貓")       => "/images/breeds/cat-ragdoll.jpg",
        ("貓", "波斯貓")       => "/images/breeds/cat-persian.jpg",
        ("貓", "美國短毛貓")   => "/images/breeds/cat-american-shorthair.jpg",
        ("貓", "緬因貓")       => "/images/breeds/cat-maine-coon.jpg",
        ("貓", _)              => "/images/breeds/cat.jpg",
        // 倉鼠
        ("倉鼠", "敘利亞倉鼠") => "/images/breeds/hamster-syrian.jpg",
        ("倉鼠", "銀狐倉鼠")   => "/images/breeds/hamster-winter-white.jpg",
        ("倉鼠", "奶茶倉鼠")   => "/images/breeds/hamster-roborovski.jpg",
        ("倉鼠", "三線倉鼠")   => "/images/breeds/hamster-campbell.jpg",
        ("倉鼠", _)            => "/images/breeds/hamster.jpg",
        // 天竺鼠
        ("天竺鼠", "無毛天竺鼠") => "/images/breeds/guinea-skinny.jpg",
        ("天竺鼠", "泰迪天竺鼠") => "/images/breeds/guinea-teddy.jpg",
        ("天竺鼠", "美種天竺鼠") => "/images/breeds/guinea-american.jpg",
        ("天竺鼠", "秘魯天竺鼠") => "/images/breeds/guinea-peruvian.jpg",
        ("天竺鼠", _)            => "/images/breeds/guinea-pig.jpg",
        // 兔子
        ("兔子", "荷蘭侏儒兔") => "/images/breeds/rabbit-netherland-dwarf.jpg",
        ("兔子", "波蘭兔")     => "/images/breeds/rabbit-polish.jpg",
        ("兔子", "獅子兔")     => "/images/breeds/rabbit-lionhead.jpg",
        ("兔子", "安哥拉兔")   => "/images/breeds/rabbit-angora.jpg",
        ("兔子", _)            => "/images/breeds/rabbit.jpg",
        // 預設
        _ => "/images/breeds/cat.jpg",
    }
}

/// 該寵物類型的所有品種列表（前端品種下拉用）。
pub fn breeds_for(pet_type: &str) -> &'static [&'static str] {
    match pet_type {
        "狗"     => &["柯基犬", "博美犬", "黃金獵犬", "貴賓犬", "比熊犬", "柴犬"],
        "貓"     => &["蘇格蘭摺耳貓", "英國短毛貓", "布偶貓", "波斯貓", "美國短毛貓", "緬因貓"],
        "倉鼠"   => &["敘利亞倉鼠", "銀狐倉鼠", "奶茶倉鼠", "三線倉鼠"],
        "天竺鼠" => &["無毛天竺鼠", "泰迪天竺鼠", "美種天竺鼠", "秘魯天竺鼠"],
        "兔子"   => &["荷蘭侏儒兔", "波蘭兔", "獅子兔", "安哥拉兔"],
        _ => &[],
    }
}
