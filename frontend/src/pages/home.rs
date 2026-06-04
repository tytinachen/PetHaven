use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::Value;
use crate::{CurrentUser, api};

fn nav_to(path: &str) {
    let _ = web_sys::window().unwrap().location().set_href(path);
}

fn scroll_to(id: &str) {
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Some(el) = doc.get_element_by_id(id) {
                el.scroll_into_view_with_bool(true);
            }
        }
    }
}

fn star_str(rating: u64) -> String {
    "★".repeat(rating as usize) + &"☆".repeat(5 - rating as usize)
}

struct GroomerInfo {
    name: &'static str,
    title: &'static str,
    specialty: &'static str,
    services: &'static str,
    avatar_emoji: &'static str,
    avatar_photo: Option<&'static str>,
    photos: &'static [&'static str],
}

struct EnvArea {
    name: &'static str,
    desc: &'static str,
    emoji: &'static str,
    photo_url: &'static str,
}

struct PetBreed {
    breed: &'static str,
    image: &'static str,
}

struct PetKind {
    image: &'static str,
    name: &'static str,
    color: &'static str,
    breeds: &'static [PetBreed],
}

static GROOMERS: &[GroomerInfo] = &[
    GroomerInfo {
        name: "Vivian",
        title: "資深寵物美容師・10年經驗",
        specialty: "犬貓全套美容專家",
        // 全透明美容室一對一服務，週一至週五 09:00–18:00（午休 12–13 時）
        services: "犬貓洗澡・剪毛・全套美容・耳道清潔・指甲修剪",
        avatar_emoji: "face",
        avatar_photo: None, // 放頭貼：Some("/images/groomer-vivian.avif")
        photos: &[
            "/images/wonderpet-1.jpg",
            "/images/pettalk-grooming.jpg",
            "/images/wonderpet-3.jpg",
        ],
    },
    GroomerInfo {
        name: "Ariel",
        title: "造型・小動物照護師",
        specialty: "染色造型・小動物護理",
        // 週三至週日 10:00–19:00（午休 13–14 時）
        services: "犬貓洗澡・染色造型・小動物梳毛護理・兔子・天竺鼠",
        avatar_emoji: "face",
        avatar_photo: None, // 放頭貼：Some("/images/groomer-ariel.avif")
        photos: &[
            "/images/petpark-grooming-dog.jpg",
            "/images/wonderpet-2.jpg",
            "/images/cybassets-grooming.jpg",
        ],
    },
    GroomerInfo {
        name: "Momo",
        title: "小動物專員・特寵認證",
        specialty: "特寵照護・指甲修剪",
        // 週二、四、六 09:00–17:00（午休 12–13 時）
        services: "兔子・天竺鼠・倉鼠梳毛・全物種指甲修剪・基礎洗澡",
        avatar_emoji: "face",
        avatar_photo: None, // 放頭貼：Some("/images/groomer-momo.avif")
        photos: &[
            "/images/lucky-rabbit-feed.jpg",
            "/images/lucky-guinea-pig2.jpg",
            "/images/rabbit-org.jpg",
        ],
    },
];

static ENV_AREAS: &[EnvArea] = &[
    EnvArea {
        name: "犬貓美容室",
        desc: "全透明櫥窗設計，公開作業過程，監視器零死角全天候運作。配備開放式暖烘平台、紅外線保溫燈與大功率掃水機，讓美容過程舒適安心。",
        emoji: "✂️",
        photo_url: "/images/3536.webp",
    },
    EnvArea {
        name: "SPA 水療區",
        desc: "引進高濃度微氣泡臭氧水療機與 SPA 按摩浴缸，深層清潔毛孔、殺菌除味、活化毛囊，100% 天然低敏配方，無需洗毛精也能洗得乾淨柔順。",
        emoji: "🛁",
        photo_url: "/images/3537.webp",
    },
    EnvArea {
        name: "貓咪獨立套房",
        desc: "木質格層獨立空間，每間配備貓窩、攀爬架與躲藏角落，溫度 22–26°C 恆溫控制，讓喜歡獨處的貓咪在熟悉節奏中安心休息。",
        emoji: "🐈",
        photo_url: "/images/lucky-cat-lodge.jpg",
    },
    EnvArea {
        name: "貓咪活動空間",
        desc: "寬敞的貓咪公共活動室，設有大型貓跳台、隧道與玩具，每日定時開放放風，讓愛運動的貓咪盡情探索、消耗精力。",
        emoji: "🐾",
        photo_url: "/images/lucky-cat-play.jpg",
    },
    EnvArea {
        name: "兔子住宿區",
        desc: "獨立透明隔間，附草架、木質玩具與躲避屋，溫度 18–22°C 恆溫，每日定時陪伴放風並拍照回報，讓毛孩住得像在家一樣。",
        emoji: "🐇",
        photo_url: "/images/lucky-rabbit-room.jpg",
    },
    EnvArea {
        name: "小動物照護區",
        desc: "天竺鼠、倉鼠專屬溫控空間（18–24°C），大型籠舍搭配軟墊、草架與豐富化玩具，由具備特寵認證的照護師專責照顧。",
        emoji: "🐹",
        photo_url: "/images/lucky-guinea-pig1.jpg",
    },
];

static PET_KINDS: &[PetKind] = &[
    PetKind {
        image: "/images/breeds/dog.jpg",
        name: "狗狗",
        color: "#e8d8c4",
        breeds: &[
            PetBreed { breed: "柯基犬",   image: "/images/breeds/dog-corgi.jpg" },
            PetBreed { breed: "博美犬",   image: "/images/breeds/dog-pomeranian.jpg" },
            PetBreed { breed: "黃金獵犬", image: "/images/breeds/dog-golden.jpg" },
            PetBreed { breed: "貴賓犬",   image: "/images/breeds/dog-poodle.jpg" },
            PetBreed { breed: "比熊犬",   image: "/images/breeds/dog-bichon.jpg" },
            PetBreed { breed: "柴犬",     image: "/images/breeds/dog-shiba.jpg" },
        ],
    },
    PetKind {
        image: "/images/breeds/cat.jpg",
        name: "貓咪",
        color: "#c4d4cc",
        breeds: &[
            PetBreed { breed: "蘇格蘭摺耳貓", image: "/images/breeds/cat-scottish-fold.jpg" },
            PetBreed { breed: "英國短毛貓",   image: "/images/breeds/cat-british-shorthair.jpg" },
            PetBreed { breed: "布偶貓",       image: "/images/breeds/cat-ragdoll.jpg" },
            PetBreed { breed: "波斯貓",       image: "/images/breeds/cat-persian.jpg" },
            PetBreed { breed: "美國短毛貓",   image: "/images/breeds/cat-american-shorthair.jpg" },
            PetBreed { breed: "緬因貓",       image: "/images/breeds/cat-maine-coon.jpg" },
        ],
    },
    PetKind {
        image: "/images/breeds/hamster.jpg",
        name: "倉鼠",
        color: "#c8d8e4",
        breeds: &[
            PetBreed { breed: "敘利亞倉鼠", image: "/images/breeds/hamster-syrian.jpg" },
            PetBreed { breed: "銀狐倉鼠",   image: "/images/breeds/hamster-winter-white.jpg" },
            PetBreed { breed: "奶茶倉鼠",   image: "/images/breeds/hamster-roborovski.jpg" },
            PetBreed { breed: "三線倉鼠",   image: "/images/breeds/hamster-campbell.jpg" },
        ],
    },
    PetKind {
        image: "/images/breeds/guinea-pig.jpg",
        name: "天竺鼠",
        color: "#e8d8c4",
        breeds: &[
            PetBreed { breed: "無毛天竺鼠", image: "/images/breeds/guinea-skinny.jpg" },
            PetBreed { breed: "泰迪天竺鼠", image: "/images/breeds/guinea-teddy.jpg" },
            PetBreed { breed: "美種天竺鼠", image: "/images/breeds/guinea-american.jpg" },
            PetBreed { breed: "秘魯天竺鼠", image: "/images/breeds/guinea-peruvian.jpg" },
        ],
    },
    PetKind {
        image: "/images/breeds/rabbit.jpg",
        name: "兔子",
        color: "#c4d4cc",
        breeds: &[
            PetBreed { breed: "荷蘭侏儒兔", image: "/images/breeds/rabbit-netherland-dwarf.jpg" },
            PetBreed { breed: "波蘭兔",     image: "/images/breeds/rabbit-polish.jpg" },
            PetBreed { breed: "獅子兔",     image: "/images/breeds/rabbit-lionhead.jpg" },
            PetBreed { breed: "安哥拉兔",   image: "/images/breeds/rabbit-angora.jpg" },
        ],
    },
];

#[component]
pub fn HomePage(user: RwSignal<Option<CurrentUser>>) -> impl IntoView {
    let is_logged_in = move || user.get().is_some();
    let user_name = move || user.get().map(|u| u.name.clone()).unwrap_or_default();

    // Reviews carousel
    let reviews: RwSignal<Vec<Value>> = RwSignal::new(vec![]);
    let review_idx = RwSignal::new(0usize);

    spawn_local(async move {
        if let Ok(data) = api::get::<Value>("/reviews").await {
            if let Some(arr) = data.as_array() {
                let limited: Vec<Value> = arr.iter().take(12).cloned().collect();
                reviews.set(limited);
            }
        }
    });

    {
        use wasm_bindgen::prelude::Closure;
        use wasm_bindgen::JsCast;
        let window = web_sys::window().unwrap();
        let cb = Closure::wrap(Box::new(move || {
            let len = reviews.get_untracked().len();
            if len > 0 {
                review_idx.update(|i| *i = (*i + 1) % len);
            }
        }) as Box<dyn Fn()>);
        let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(), 4500);
        cb.forget();
    }

    // Groomer photo index per groomer
    let g0_idx = RwSignal::new(0usize);
    let g1_idx = RwSignal::new(0usize);
    let g2_idx = RwSignal::new(0usize);

    view! {
        <div style="min-height:100vh;background:var(--cream);display:flex;flex-direction:column">

            // ── Sticky Navbar ──
            <nav style="
                background:rgba(255,249,244,0.97);
                backdrop-filter:blur(8px);
                position:sticky;top:0;z-index:200;
                border-bottom:1.5px solid var(--latte);
                box-shadow:0 2px 16px rgba(160,120,80,0.10);
                padding:0.7rem 2rem;
                display:flex;align-items:center;justify-content:space-between;
                gap:1rem;
            ">
                <span style="font-size:1.35rem;font-weight:800;color:var(--caramel);white-space:nowrap;cursor:pointer"
                    on:click=|_| scroll_to("hero")>
                    "🐾 Pet Haven 寵物棲所"
                </span>
                <div style="display:flex;align-items:center;gap:0.25rem;flex-wrap:wrap">
                    <button class="nav-link-btn" on:click=|_| scroll_to("services")><span class="ms">"content_cut"</span>" 服務項目"</button>
                    <button class="nav-link-btn" on:click=|_| scroll_to("groomers")><span class="ms">"medical_services"</span>" 美容師介紹"</button>
                    <button class="nav-link-btn" on:click=|_| scroll_to("environment")><span class="ms">"home"</span>" 環境介紹"</button>
                    <button class="nav-link-btn" on:click=|_| scroll_to("pets")>"🐾 適合寵物"</button>
                    <button class="nav-link-btn" on:click=|_| scroll_to("reviews")><span class="ms">"chat_bubble"</span>" 顧客評價"</button>
                    <button class="nav-link-btn" on:click=|_| scroll_to("contact")><span class="ms">"phone"</span>" 預約諮詢"</button>
                    {move || if is_logged_in() {
                        view! {
                            <span style="color:var(--text-mid);font-size:0.85rem;margin-left:0.5rem">
                                {format!("歡迎，{}", user_name())}
                            </span>
                            <button class="btn btn-primary" style="padding:0.35rem 1rem;font-size:0.85rem;margin-left:0.3rem"
                                on:click=move |_| nav_to("/dashboard")><span class="ms">"rocket_launch"</span>" 進入系統"</button>
                        }.into_any()
                    } else {
                        view! {
                            <button class="btn" style="background:var(--caramel);color:white;padding:0.38rem 1.2rem;font-size:0.88rem;border-radius:var(--radius-md);margin-left:0.5rem;font-weight:700"
                                on:click=move |_| nav_to("/login")><span class="ms">"key"</span>" 會員登入"</button>
                        }.into_any()
                    }}
                </div>
            </nav>

            // ── Hero ──
            <section id="hero" style="
                background:linear-gradient(135deg, var(--latte) 0%, var(--sage-light) 55%, var(--mist-light) 100%);
                padding:6rem 2rem 5rem;
                text-align:center;
                position:relative;
                overflow:hidden;
            ">
                <div style="font-size:5rem;margin-bottom:1.2rem;animation:float 3s ease-in-out infinite">"🐾"</div>
                <h1 style="font-size:2.8rem;font-weight:900;color:var(--caramel);margin-bottom:0.8rem;letter-spacing:-0.5px">
                    "Pet Haven 寵物棲所"
                </h1>
                <p style="font-size:1.2rem;color:var(--text-mid);max-width:560px;margin:0 auto 0.6rem;line-height:1.8">
                    "讓每一隻毛孩都能獲得最溫柔的照顧"
                </p>
                <p style="font-size:1rem;color:var(--text-soft);max-width:480px;margin:0 auto 2.5rem;line-height:1.7">
                    "專業美容・舒適旅宿・細心照護，一站式寵物服務體驗"
                </p>
                <div style="display:flex;gap:1rem;justify-content:center;flex-wrap:wrap">
                    {move || if is_logged_in() {
                        view! {
                            <button class="btn btn-primary"
                                style="padding:0.85rem 2.4rem;font-size:1.05rem;border-radius:var(--radius-lg)"
                                on:click=move |_| nav_to("/dashboard")>
                                <span class="ms">"rocket_launch"</span>" 進入會員系統"
                            </button>
                        }.into_any()
                    } else {
                        view! {
                            <button class="btn btn-primary"
                                style="padding:0.85rem 2.4rem;font-size:1.05rem;border-radius:var(--radius-lg)"
                                on:click=move |_| nav_to("/login")>
                                <span class="ms">"login"</span>" 立即登入 / 加入會員"
                            </button>
                        }.into_any()
                    }}
                    <button class="btn"
                        style="padding:0.85rem 2rem;font-size:1.05rem;border-radius:var(--radius-lg);background:white;color:var(--caramel);border:2px solid var(--latte-dark)"
                        on:click=|_| scroll_to("services")>
                        "探索服務內容"
                    </button>
                </div>
            </section>

            // ── 服務項目介紹 ──
            <section id="services" style="padding:5rem 2rem;max-width:1100px;margin:0 auto;width:100%">
                <div style="text-align:center;margin-bottom:3rem">
                    <div style="font-size:2.5rem;margin-bottom:0.8rem"><span class="ms" style="font-size:2.5rem">"content_cut"</span></div>
                    <h2 style="font-size:2rem;font-weight:900;color:var(--caramel);margin-bottom:0.75rem">"我們的服務項目"</h2>
                    <p style="color:var(--text-soft);font-size:1rem;max-width:500px;margin:0 auto">
                        "從基礎清潔到進階美容造型，全方位滿足您寵物的需求"
                    </p>
                </div>
                <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:2rem">

                    // 洗澡・剪毛（小美容）
                    <div class="service-card" style="background:linear-gradient(135deg,#fff9f4,#f0e8dc);border:1.5px solid var(--latte)">
                        <img src="/images/petpark-salon2.jpg"
                            style="width:100%;height:200px;object-fit:cover;border-radius:16px 16px 0 0" alt="犬貓洗澡剪毛" />
                        <div style="padding:1.5rem">
                            <div style="font-size:2rem;margin-bottom:0.5rem"><span class="ms" style="font-size:2rem">"bathtub"</span></div>
                            <h3 style="font-size:1.2rem;font-weight:800;color:var(--caramel);margin-bottom:0.5rem">"洗澡・剪毛（小美容）"</h3>
                            <p style="color:var(--text-soft);font-size:0.92rem;line-height:1.65;margin-bottom:1rem">
                                "兩道洗淨＋吹整梳理＋局部修剪（足緣・臉部雜毛），使用 100% 天然低敏洗毛精，一對一專業服務。"
                            </p>
                            <div style="display:flex;flex-wrap:wrap;gap:0.4rem">
                                <span class="tag-badge">"🐕 犬貓適用"</span>
                                <span class="tag-badge">"約 1.5 小時"</span>
                                <span class="tag-badge">"NT$1,200 起"</span>
                            </div>
                        </div>
                    </div>

                    // 全套美容（大美容）
                    <div class="service-card" style="background:linear-gradient(135deg,#f4f9f6,#e0ecdf);border:1.5px solid var(--sage-light)">
                        <img src="/images/petpark-salon1.jpg"
                            style="width:100%;height:200px;object-fit:cover;border-radius:16px 16px 0 0" alt="犬貓全套美容" />
                        <div style="padding:1.5rem">
                            <div style="font-size:2rem;margin-bottom:0.5rem"><span class="ms" style="font-size:2rem">"content_cut"</span></div>
                            <h3 style="font-size:1.2rem;font-weight:800;color:var(--caramel);margin-bottom:0.5rem">"全套美容（大美容）"</h3>
                            <p style="color:var(--text-soft);font-size:0.92rem;line-height:1.65;margin-bottom:1rem">
                                "SPA 臭氧氣泡浴深層清潔＋全身造型精修，含指甲修剪、耳道清潔，讓毛孩煥然一新、香氣持久。"
                            </p>
                            <div style="display:flex;flex-wrap:wrap;gap:0.4rem">
                                <span class="tag-badge">"🐕 犬貓適用"</span>
                                <span class="tag-badge">"約 2 小時"</span>
                                <span class="tag-badge">"NT$1,800 起"</span>
                            </div>
                        </div>
                    </div>

                    // 舒適旅宿
                    <div class="service-card" style="background:linear-gradient(135deg,#f4f7fa,#dce6f0);border:1.5px solid var(--mist-light)">
                        <img src="/images/lucky-cat-lodge.jpg"
                            style="width:100%;height:200px;object-fit:cover;border-radius:16px 16px 0 0" alt="貓咪獨立旅宿" />
                        <div style="padding:1.5rem">
                            <div style="font-size:2rem;margin-bottom:0.5rem"><span class="ms" style="font-size:2rem">"cottage"</span></div>
                            <h3 style="font-size:1.2rem;font-weight:800;color:var(--caramel);margin-bottom:0.5rem">"舒適旅宿"</h3>
                            <p style="color:var(--text-soft);font-size:0.92rem;line-height:1.65;margin-bottom:1rem">
                                "提供舒適乾淨的獨立住宿空間，專人照護、定時餵食、每日拍照回報，讓您安心出遊。"
                            </p>
                            <div style="display:flex;flex-wrap:wrap;gap:0.4rem">
                                <span class="tag-badge">"犬貓標準 NT$600/晚"</span>
                                <span class="tag-badge">"犬貓豪華 NT$900/晚"</span>
                                <span class="tag-badge">"兔子 NT$400/晚"</span>
                                <span class="tag-badge">"天竺鼠 NT$250起/晚"</span>
                                <span class="tag-badge">"每日照片回報"</span>
                            </div>
                        </div>
                    </div>

                    // 耳道清潔・指甲修剪
                    <div class="service-card" style="background:linear-gradient(135deg,#fff9f4,#f0e8dc);border:1.5px solid var(--latte)">
                        <img src="/images/petpark-salon7.jpg"
                            style="width:100%;height:200px;object-fit:cover;border-radius:16px 16px 0 0" alt="指甲修剪耳道清潔" />
                        <div style="padding:1.5rem">
                            <div style="font-size:2rem;margin-bottom:0.5rem"><span class="ms" style="font-size:2rem">"hearing"</span></div>
                            <h3 style="font-size:1.2rem;font-weight:800;color:var(--caramel);margin-bottom:0.5rem">"耳道・指甲清潔"</h3>
                            <p style="color:var(--text-soft);font-size:0.92rem;line-height:1.65;margin-bottom:1rem">
                                "定期耳道清潔預防耳炎、拔耳毛；指甲修剪避免抓傷。全物種適用，可單項預約或搭配美容加購。"
                            </p>
                            <div style="display:flex;flex-wrap:wrap;gap:0.4rem">
                                <span class="tag-badge">"全物種適用"</span>
                                <span class="tag-badge">"約 20 分鐘"</span>
                                <span class="tag-badge">"NT$150 / 項"</span>
                            </div>
                        </div>
                    </div>

                    // 小動物梳毛護理
                    <div class="service-card" style="background:linear-gradient(135deg,#f4f9f6,#e0ecdf);border:1.5px solid var(--sage-light)">
                        <img src="/images/lucky-guinea-pig1.jpg"
                            style="width:100%;height:200px;object-fit:cover;border-radius:16px 16px 0 0" alt="天竺鼠梳毛護理" />
                        <div style="padding:1.5rem">
                            <div style="font-size:2rem;margin-bottom:0.5rem"><span class="ms" style="font-size:2rem">"pets"</span></div>
                            <h3 style="font-size:1.2rem;font-weight:800;color:var(--caramel);margin-bottom:0.5rem">"小動物梳毛護理"</h3>
                            <p style="color:var(--text-soft);font-size:0.92rem;line-height:1.65;margin-bottom:1rem">
                                "天竺鼠、兔子專屬梳毛清潔，含指甲修剪。溫和安撫手法，照護師具特寵字號認證，讓小動物維持健康整潔。"
                            </p>
                            <div style="display:flex;flex-wrap:wrap;gap:0.4rem">
                                <span class="tag-badge">"🐇 兔子・天竺鼠・倉鼠"</span>
                                <span class="tag-badge">"約 30 分鐘"</span>
                                <span class="tag-badge">"NT$280 起"</span>
                            </div>
                        </div>
                    </div>

                    // 完整服務紀錄
                    <div class="service-card" style="background:linear-gradient(135deg,#f4f7fa,#dce6f0);border:1.5px solid var(--mist-light)">
                        <img src="/images/petpark-grooming-cat.jpg"
                            style="width:100%;height:200px;object-fit:cover;border-radius:16px 16px 0 0" alt="貓咪美容服務紀錄" />
                        <div style="padding:1.5rem">
                            <div style="font-size:2rem;margin-bottom:0.5rem"><span class="ms" style="font-size:2rem">"assignment"</span></div>
                            <h3 style="font-size:1.2rem;font-weight:800;color:var(--caramel);margin-bottom:0.5rem">"完整服務紀錄"</h3>
                            <p style="color:var(--text-soft);font-size:0.92rem;line-height:1.65;margin-bottom:1rem">
                                "每次服務皆有詳細紀錄，含飲食狀況、健康觀察與美容前後對比照，會員可隨時登入線上查閱。"
                            </p>
                            <div style="display:flex;flex-wrap:wrap;gap:0.4rem">
                                <span class="tag-badge">"前後對比照"</span>
                                <span class="tag-badge">"健康紀錄"</span>
                                <span class="tag-badge">"線上查閱"</span>
                            </div>
                        </div>
                    </div>

                </div>
            </section>

            // ── 美容師介紹 ──
            <section id="groomers" style="
                background:linear-gradient(180deg,var(--milk-white) 0%,var(--cream) 100%);
                border-top:1.5px solid var(--latte);
                padding:5rem 2rem;
            ">
                <div style="max-width:1100px;margin:0 auto">
                    <div style="text-align:center;margin-bottom:3rem">
                        <div style="font-size:2.5rem;margin-bottom:0.8rem"><span class="ms" style="font-size:2.5rem">"medical_services"</span></div>
                        <h2 style="font-size:2rem;font-weight:900;color:var(--caramel);margin-bottom:0.75rem">"專業美容師團隊"</h2>
                        <p style="color:var(--text-soft);font-size:1rem;max-width:500px;margin:0 auto">
                            "每位美容師皆持有專業認證，用愛心與技術呵護您的毛孩"
                        </p>
                    </div>

                    <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:2rem">

                        // Groomer 0
                        <div class="groomer-card">
                            <div style="position:relative;height:260px;overflow:hidden;border-radius:16px 16px 0 0">
                                <img src=move || GROOMERS[0].photos[g0_idx.get()]
                                    style="width:100%;height:100%;object-fit:cover;transition:opacity 0.5s"
                                    alt="美容師服務照" />
                                <div style="position:absolute;bottom:0.7rem;right:0.8rem;display:flex;gap:0.4rem">
                                    {(0..GROOMERS[0].photos.len()).map(|i| view! {
                                        <button
                                            style=move || format!(
                                                "width:8px;height:8px;border-radius:50%;border:1.5px solid white;\
                                                 padding:0;cursor:pointer;transition:background 0.3s;\
                                                 background:{};",
                                                if g0_idx.get() == i { "white" } else { "rgba(255,255,255,0.35)" }
                                            )
                                            on:click=move |_| g0_idx.set(i) />
                                    }).collect_view()}
                                </div>
                                <button style="position:absolute;left:0.6rem;top:50%;transform:translateY(-50%);background:rgba(255,255,255,0.7);border:none;border-radius:50%;width:32px;height:32px;cursor:pointer;font-size:1rem"
                                    on:click=move |_| g0_idx.update(|i| *i = i.checked_sub(1).unwrap_or(GROOMERS[0].photos.len()-1))>
                                    "‹"
                                </button>
                                <button style="position:absolute;right:0.6rem;top:50%;transform:translateY(-50%);background:rgba(255,255,255,0.7);border:none;border-radius:50%;width:32px;height:32px;cursor:pointer;font-size:1rem"
                                    on:click=move |_| g0_idx.update(|i| *i = (*i + 1) % GROOMERS[0].photos.len())>
                                    "›"
                                </button>
                            </div>
                            <div style="padding:1.5rem">
                                <div style="display:flex;align-items:center;gap:0.8rem;margin-bottom:0.8rem">
                                    <div style="width:48px;height:48px;border-radius:50%;overflow:hidden;background:linear-gradient(135deg,var(--latte),var(--caramel));display:flex;align-items:center;justify-content:center;font-size:1.5rem;flex-shrink:0">
                                        {match GROOMERS[0].avatar_photo {
                                            Some(url) => view! { <img src=url style="width:100%;height:100%;object-fit:cover" alt=GROOMERS[0].name /> }.into_any(),
                                            None => view! { <span class="ms" style="color:white">{GROOMERS[0].avatar_emoji}</span> }.into_any(),
                                        }}
                                    </div>
                                    <div>
                                        <div style="font-weight:800;font-size:1.1rem;color:var(--caramel)">{GROOMERS[0].name}</div>
                                        <div style="font-size:0.82rem;color:var(--text-soft)">{GROOMERS[0].title}</div>
                                    </div>
                                </div>
                                <div style="display:inline-block;background:var(--sage-light);color:var(--sage-dark);padding:0.25rem 0.8rem;border-radius:var(--radius-sm);font-size:0.8rem;font-weight:700;margin-bottom:0.8rem">
                                    {GROOMERS[0].specialty}
                                </div>
                                <p style="color:var(--text-soft);font-size:0.9rem;line-height:1.6">{GROOMERS[0].services}</p>
                            </div>
                        </div>

                        // Groomer 1
                        <div class="groomer-card">
                            <div style="position:relative;height:260px;overflow:hidden;border-radius:16px 16px 0 0">
                                <img src=move || GROOMERS[1].photos[g1_idx.get()]
                                    style="width:100%;height:100%;object-fit:cover;transition:opacity 0.5s"
                                    alt="美容師服務照" />
                                <div style="position:absolute;bottom:0.7rem;right:0.8rem;display:flex;gap:0.4rem">
                                    {(0..GROOMERS[1].photos.len()).map(|i| view! {
                                        <button
                                            style=move || format!(
                                                "width:8px;height:8px;border-radius:50%;border:1.5px solid white;\
                                                 padding:0;cursor:pointer;transition:background 0.3s;\
                                                 background:{};",
                                                if g1_idx.get() == i { "white" } else { "rgba(255,255,255,0.35)" }
                                            )
                                            on:click=move |_| g1_idx.set(i) />
                                    }).collect_view()}
                                </div>
                                <button style="position:absolute;left:0.6rem;top:50%;transform:translateY(-50%);background:rgba(255,255,255,0.7);border:none;border-radius:50%;width:32px;height:32px;cursor:pointer;font-size:1rem"
                                    on:click=move |_| g1_idx.update(|i| *i = i.checked_sub(1).unwrap_or(GROOMERS[1].photos.len()-1))>
                                    "‹"
                                </button>
                                <button style="position:absolute;right:0.6rem;top:50%;transform:translateY(-50%);background:rgba(255,255,255,0.7);border:none;border-radius:50%;width:32px;height:32px;cursor:pointer;font-size:1rem"
                                    on:click=move |_| g1_idx.update(|i| *i = (*i + 1) % GROOMERS[1].photos.len())>
                                    "›"
                                </button>
                            </div>
                            <div style="padding:1.5rem">
                                <div style="display:flex;align-items:center;gap:0.8rem;margin-bottom:0.8rem">
                                    <div style="width:48px;height:48px;border-radius:50%;overflow:hidden;background:linear-gradient(135deg,var(--mist-light),var(--mist));display:flex;align-items:center;justify-content:center;font-size:1.5rem;flex-shrink:0">
                                        {match GROOMERS[1].avatar_photo {
                                            Some(url) => view! { <img src=url style="width:100%;height:100%;object-fit:cover" alt=GROOMERS[1].name /> }.into_any(),
                                            None => view! { <span class="ms" style="color:white">{GROOMERS[1].avatar_emoji}</span> }.into_any(),
                                        }}
                                    </div>
                                    <div>
                                        <div style="font-weight:800;font-size:1.1rem;color:var(--caramel)">{GROOMERS[1].name}</div>
                                        <div style="font-size:0.82rem;color:var(--text-soft)">{GROOMERS[1].title}</div>
                                    </div>
                                </div>
                                <div style="display:inline-block;background:var(--mist-light);color:var(--mist-dark);padding:0.25rem 0.8rem;border-radius:var(--radius-sm);font-size:0.8rem;font-weight:700;margin-bottom:0.8rem">
                                    {GROOMERS[1].specialty}
                                </div>
                                <p style="color:var(--text-soft);font-size:0.9rem;line-height:1.6">{GROOMERS[1].services}</p>
                            </div>
                        </div>

                        // Groomer 2
                        <div class="groomer-card">
                            <div style="position:relative;height:260px;overflow:hidden;border-radius:16px 16px 0 0">
                                <img src=move || GROOMERS[2].photos[g2_idx.get()]
                                    style="width:100%;height:100%;object-fit:cover;transition:opacity 0.5s"
                                    alt="美容師服務照" />
                                <div style="position:absolute;bottom:0.7rem;right:0.8rem;display:flex;gap:0.4rem">
                                    {(0..GROOMERS[2].photos.len()).map(|i| view! {
                                        <button
                                            style=move || format!(
                                                "width:8px;height:8px;border-radius:50%;border:1.5px solid white;\
                                                 padding:0;cursor:pointer;transition:background 0.3s;\
                                                 background:{};",
                                                if g2_idx.get() == i { "white" } else { "rgba(255,255,255,0.35)" }
                                            )
                                            on:click=move |_| g2_idx.set(i) />
                                    }).collect_view()}
                                </div>
                                <button style="position:absolute;left:0.6rem;top:50%;transform:translateY(-50%);background:rgba(255,255,255,0.7);border:none;border-radius:50%;width:32px;height:32px;cursor:pointer;font-size:1rem"
                                    on:click=move |_| g2_idx.update(|i| *i = i.checked_sub(1).unwrap_or(GROOMERS[2].photos.len()-1))>
                                    "‹"
                                </button>
                                <button style="position:absolute;right:0.6rem;top:50%;transform:translateY(-50%);background:rgba(255,255,255,0.7);border:none;border-radius:50%;width:32px;height:32px;cursor:pointer;font-size:1rem"
                                    on:click=move |_| g2_idx.update(|i| *i = (*i + 1) % GROOMERS[2].photos.len())>
                                    "›"
                                </button>
                            </div>
                            <div style="padding:1.5rem">
                                <div style="display:flex;align-items:center;gap:0.8rem;margin-bottom:0.8rem">
                                    <div style="width:48px;height:48px;border-radius:50%;overflow:hidden;background:linear-gradient(135deg,var(--sage-light),var(--sage));display:flex;align-items:center;justify-content:center;font-size:1.5rem;flex-shrink:0">
                                        {match GROOMERS[2].avatar_photo {
                                            Some(url) => view! { <img src=url style="width:100%;height:100%;object-fit:cover" alt=GROOMERS[2].name /> }.into_any(),
                                            None => view! { <span class="ms" style="color:white">{GROOMERS[2].avatar_emoji}</span> }.into_any(),
                                        }}
                                    </div>
                                    <div>
                                        <div style="font-weight:800;font-size:1.1rem;color:var(--caramel)">{GROOMERS[2].name}</div>
                                        <div style="font-size:0.82rem;color:var(--text-soft)">{GROOMERS[2].title}</div>
                                    </div>
                                </div>
                                <div style="display:inline-block;background:var(--sage-light);color:var(--sage-dark);padding:0.25rem 0.8rem;border-radius:var(--radius-sm);font-size:0.8rem;font-weight:700;margin-bottom:0.8rem">
                                    {GROOMERS[2].specialty}
                                </div>
                                <p style="color:var(--text-soft);font-size:0.9rem;line-height:1.6">{GROOMERS[2].services}</p>
                            </div>
                        </div>

                    </div>
                </div>
            </section>

            // ── 環境介紹與導覽 ──
            <section id="environment" style="padding:5rem 2rem;max-width:1200px;margin:0 auto;width:100%">
                <div style="text-align:center;margin-bottom:3rem">
                    <div style="font-size:2.5rem;margin-bottom:0.8rem"><span class="ms" style="font-size:2.5rem">"home"</span></div>
                    <h2 style="font-size:2rem;font-weight:900;color:var(--caramel);margin-bottom:0.75rem">"環境介紹與空間導覽"</h2>
                    <p style="color:var(--text-soft);font-size:1rem;max-width:520px;margin:0 auto">
                        "寬敞舒適的現代化設施，讓每一隻毛孩都能在最安心的環境中被照顧"
                    </p>
                </div>
                <div style="display:grid;grid-template-columns:repeat(auto-fill,minmax(340px,1fr));gap:1.8rem">
                    {ENV_AREAS.iter().map(|area| view! {
                        <div class="env-card">
                            <div style="overflow:hidden;border-radius:14px 14px 0 0;height:220px;position:relative">
                                <img src=area.photo_url
                                    style="width:100%;height:100%;object-fit:cover;transition:transform 0.4s"
                                    class="env-img"
                                    alt=area.name />
                                <div style="
                                    position:absolute;top:0.8rem;left:0.8rem;
                                    background:rgba(255,255,255,0.88);
                                    border-radius:var(--radius-sm);
                                    padding:0.25rem 0.7rem;
                                    font-size:0.82rem;font-weight:700;
                                    color:var(--caramel);
                                ">
                                    {format!("{} {}", area.emoji, area.name)}
                                </div>
                            </div>
                            <div style="padding:1.3rem 1.4rem 1.4rem;background:var(--milk-white)">
                                <p style="color:var(--text-soft);font-size:0.9rem;line-height:1.65">{area.desc}</p>
                            </div>
                        </div>
                    }).collect_view()}
                </div>
            </section>

            // ── 適合寵物種類 ──
            <section id="pets" style="
                background:linear-gradient(135deg,var(--sage-light) 0%,var(--mist-light) 60%,var(--latte) 100%);
                padding:5rem 2rem;
            ">
                <div style="max-width:1100px;margin:0 auto">
                    <div style="text-align:center;margin-bottom:3rem">
                        <div style="font-size:2.5rem;margin-bottom:0.8rem">"🐾"</div>
                        <h2 style="font-size:2rem;font-weight:900;color:var(--caramel);margin-bottom:0.75rem">"我們服務的寵物種類"</h2>
                        <p style="color:var(--text-mid);font-size:1rem;max-width:500px;margin:0 auto">
                            "從毛茸茸的貓狗到可愛的小動物，每一種毛孩都是我們的貴賓"
                        </p>
                    </div>
                    <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:1.5rem">
                        {PET_KINDS.iter().map(|kind| view! {
                            <div style=format!(
                                "background:{};border-radius:var(--radius-lg);padding:1.8rem 1.4rem;\
                                 box-shadow:var(--shadow-card);",
                                kind.color
                            )>
                                <div style="text-align:center;margin-bottom:0.8rem">
                                    <img src=kind.image style="width:96px;height:96px;border-radius:50%;object-fit:cover;border:3px solid #fff" />
                                </div>
                                <h3 style="font-size:1.1rem;font-weight:800;color:var(--caramel);text-align:center;margin-bottom:1rem">
                                    {kind.name}
                                </h3>
                                <ul style="list-style:none;display:flex;flex-direction:column;gap:0.5rem">
                                    {kind.breeds.iter().map(|b| view! {
                                        <li style="font-size:0.85rem;color:var(--text-mid);display:flex;align-items:center;gap:0.5rem">
                                            <img src=b.image style="width:32px;height:32px;border-radius:50%;object-fit:cover;flex-shrink:0" />
                                            <span>{b.breed}</span>
                                        </li>
                                    }).collect_view()}
                                </ul>
                            </div>
                        }).collect_view()}
                    </div>
                </div>
            </section>

            // ── 顧客評價輪播 ──
            {move || {
                let revs = reviews.get();
                if revs.is_empty() {
                    return view! {
                        <section id="reviews" style="
                            background:var(--cream);
                            border-top:1.5px solid var(--latte);
                            padding:5rem 0 4rem;
                            text-align:center;
                        ">
                            <div style="padding:0 2rem">
                                <div style="font-size:2.5rem;margin-bottom:0.8rem"><span class="ms" style="font-size:2.5rem">"chat_bubble"</span></div>
                                <h2 style="font-size:2rem;font-weight:900;color:var(--caramel);margin-bottom:0.6rem">"顧客真實評價"</h2>
                                <p style="color:var(--text-soft);font-size:1rem">"載入中…"</p>
                            </div>
                        </section>
                    }.into_any();
                }
                let offset_px = review_idx.get() as f64 * 232.0;
                let total = revs.len();

                view! {
                    <section id="reviews" style="
                        background:var(--cream);
                        border-top:1.5px solid var(--latte);
                        padding:5rem 0 4rem;
                    ">
                        <div style="text-align:center;margin-bottom:2.5rem;padding:0 2rem">
                            <div style="font-size:2.5rem;margin-bottom:0.8rem"><span class="ms" style="font-size:2.5rem">"chat_bubble"</span></div>
                            <h2 style="font-size:2rem;font-weight:900;color:var(--caramel);margin-bottom:0.6rem">"顧客真實評價"</h2>
                            <p style="color:var(--text-soft);font-size:1rem">"來自真實顧客的心得分享"</p>
                        </div>

                        <div style="overflow:hidden;padding:0.5rem 2rem 1rem">
                            <div style=move || format!(
                                "display:flex;gap:16px;\
                                 transform:translateX(-{:.1}px);\
                                 transition:transform 0.5s cubic-bezier(0.4,0,0.2,1);",
                                offset_px
                            )>
                                {revs.iter().enumerate().map(|(i, rev)| {
                                    let rating = rev.get("rating").and_then(|v| v.as_u64()).unwrap_or(5);
                                    let name = rev.get("memberName").and_then(|v| v.as_str()).unwrap_or("匿名").to_string();
                                    let content = rev.get("content").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                    let photo = rev.get("photoUrls").and_then(|v| v.as_str())
                                        .and_then(|s| s.split(',').next())
                                        .map(|s| s.trim().to_string());
                                    let stars = star_str(rating);
                                    let initial = name.chars().next().unwrap_or('？').to_string();
                                    let is_active = review_idx.get() == i;

                                    view! {
                                        <div
                                            on:click=move |_| review_idx.set(i)
                                            style=move || format!(
                                                "flex:0 0 216px;width:216px;\
                                                 background:var(--milk-white);border-radius:16px;\
                                                 border:1.5px solid var(--latte);\
                                                 box-shadow:{};overflow:hidden;\
                                                 cursor:pointer;\
                                                 transition:box-shadow 0.3s,transform 0.3s;\
                                                 transform:{};",
                                                if is_active {
                                                    "0 8px 32px rgba(160,120,80,0.20)"
                                                } else {
                                                    "0 2px 10px rgba(0,0,0,0.06)"
                                                },
                                                if is_active { "translateY(-6px)" } else { "none" }
                                            )>
                                            {match photo.clone() {
                                                Some(url) => view! {
                                                    <div style="width:100%;height:130px;overflow:hidden">
                                                        <img src=url style="width:100%;height:100%;object-fit:cover" />
                                                    </div>
                                                }.into_any(),
                                                None => view! {
                                                    <div style="
                                                        width:100%;height:90px;
                                                        background:linear-gradient(135deg,var(--latte),var(--sage-light));
                                                        display:flex;align-items:center;justify-content:center;
                                                        font-size:2.2rem;
                                                    ">"🐾"</div>
                                                }.into_any(),
                                            }}
                                            <div style="padding:0.9rem 1rem 1.1rem">
                                                <div style="font-size:1rem;color:#f59e0b;letter-spacing:1px;margin-bottom:0.4rem">
                                                    {stars}
                                                </div>
                                                {if !content.is_empty() {
                                                    let preview: String = content.chars().take(40).collect();
                                                    let preview = if content.len() > 40 { format!("{}…", preview) } else { preview };
                                                    view! {
                                                        <p style="color:var(--text-mid);font-size:0.82rem;line-height:1.55;margin-bottom:0.7rem;min-height:2.5rem">
                                                            {format!("「{}」", preview)}
                                                        </p>
                                                    }.into_any()
                                                } else {
                                                    view! { <div style="min-height:2.5rem"></div> }.into_any()
                                                }}
                                                <div style="display:flex;align-items:center;gap:0.5rem">
                                                    <div style="width:28px;height:28px;border-radius:50%;flex-shrink:0;background:var(--caramel);color:white;display:flex;align-items:center;justify-content:center;font-weight:700;font-size:0.8rem">
                                                        {initial}
                                                    </div>
                                                    <span style="font-size:0.82rem;font-weight:600;color:var(--text-dark);overflow:hidden;text-overflow:ellipsis;white-space:nowrap">
                                                        {name}
                                                    </span>
                                                </div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <div style="display:flex;justify-content:center;gap:6px;margin-top:1.2rem">
                            {(0..total).map(|i| {
                                let is_active = review_idx.get() == i;
                                view! {
                                    <button
                                        style=move || format!(
                                            "width:8px;height:8px;border-radius:50%;border:none;\
                                             cursor:pointer;padding:0;transition:background 0.3s;\
                                             background:{};",
                                            if is_active { "var(--caramel)" } else { "rgba(0,0,0,0.15)" }
                                        )
                                        on:click=move |_| review_idx.set(i)
                                    />
                                }
                            }).collect_view()}
                        </div>
                    </section>
                }.into_any()
            }}

            // ── 預約諮詢 CTA ──
            <section id="contact" style="
                background:linear-gradient(135deg,var(--latte) 0%,var(--sage-light) 50%,var(--mist-light) 100%);
                padding:5rem 2rem;
                text-align:center;
            ">
                <div style="max-width:600px;margin:0 auto">
                    <div style="font-size:3rem;margin-bottom:1rem"><span class="ms" style="font-size:3rem">"phone"</span></div>
                    <h2 style="font-size:2rem;font-weight:900;color:var(--caramel);margin-bottom:0.8rem">
                        "預約諮詢"
                    </h2>
                    <p style="color:var(--text-mid);margin-bottom:0.6rem;font-size:1rem;line-height:1.7">
                        "歡迎來電或透過會員系統線上預約，我們將為您的毛孩安排最合適的服務。"
                    </p>
                    <p style="color:var(--text-soft);font-size:0.95rem;margin-bottom:2rem">
                        <span class="ms">"schedule"</span>" 週一至週日 09:00–18:00"
                    </p>
                    <div style="display:flex;gap:1rem;justify-content:center;flex-wrap:wrap">
                        {move || if is_logged_in() {
                            view! {
                                <button class="btn btn-primary"
                                    style="padding:0.85rem 2.4rem;font-size:1.05rem;border-radius:var(--radius-lg)"
                                    on:click=move |_| nav_to("/dashboard")>
                                    <span class="ms">"rocket_launch"</span>" 前往預約系統"
                                </button>
                            }.into_any()
                        } else {
                            view! {
                                <button class="btn btn-primary"
                                    style="padding:0.85rem 2.4rem;font-size:1.05rem;border-radius:var(--radius-lg)"
                                    on:click=move |_| nav_to("/login")>
                                    <span class="ms">"key"</span>" 登入後立即預約"
                                </button>
                                <button class="btn"
                                    style="padding:0.85rem 2rem;font-size:1.05rem;border-radius:var(--radius-lg);background:white;color:var(--caramel);border:2px solid var(--caramel)"
                                    on:click=move |_| nav_to("/login")>
                                    <span class="ms">"person_add"</span>" 加入會員"
                                </button>
                            }.into_any()
                        }}
                    </div>
                </div>
            </section>

            // ── Footer ──
            <footer style="
                background:var(--text-dark);
                color:var(--latte);
                padding:2.5rem 2rem;
                text-align:center;
            ">
                <div style="font-size:1.5rem;margin-bottom:0.5rem">"🐾"</div>
                <div style="font-weight:800;font-size:1.1rem;margin-bottom:0.4rem;color:var(--latte-dark)">"Pet Haven 寵物棲所"</div>
                <p style="font-size:0.85rem;opacity:0.65;margin-bottom:0.3rem">"週一至週日 09:00–18:00"</p>
                <p style="font-size:0.82rem;opacity:0.5">"© 2026 Pet Haven 寵物棲所．All rights reserved."</p>
            </footer>
        </div>
    }
}
