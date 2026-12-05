use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct HeroProps {
    pub latest_version: AttrValue,
    pub on_open_cutscene: Callback<MouseEvent>,
}

#[function_component(Hero)]
pub fn hero(props: &HeroProps) -> Html {
    let tier = use_state(|| "pc");

    let tier_desc = match *tier {
        "tablet" => "平板均衡高畫質：1.5x 銳利解析度、中距離高畫質陰影、寬螢幕觸控踏板與高密度街景。",
        "mobile" => "手機流暢觸控：60fps 動態空間回收、步行與駕駛操作分離、大尺寸虛擬方向盤與觸控撬鎖／破窗偷車。",
        _ => "電腦旗艦 3A（主力推薦）：60FPS 鎖幀硬體 MSAA、幾何合併極速渲染、最高 4096 陰影貼圖與台灣國產街車／雙側高架交流道。",
    };

    let set_pc = {
        let tier = tier.clone();
        Callback::from(move |_| tier.set("pc"))
    };
    let set_tablet = {
        let tier = tier.clone();
        Callback::from(move |_| tier.set("tablet"))
    };
    let set_mobile = {
        let tier = tier.clone();
        Callback::from(move |_| tier.set("mobile"))
    };

    html! {
        <section id="top" class="relative min-h-[86vh] flex items-center overflow-hidden">
            <img src="assets/hero-harbor.jpg" alt="布袋GTA漁港夕陽主視覺" class="absolute inset-0 h-full w-full object-cover object-center" />
            <div class="absolute inset-0 bg-gradient-to-t from-night via-night/75 to-night/45"></div>
            <div class="absolute inset-0 bg-gradient-to-r from-night/95 via-night/70 to-transparent"></div>

            <div class="relative z-10 mx-auto max-w-7xl px-4 py-14 sm:px-6 lg:px-8 w-full">
                <div class="grid gap-10 lg:grid-cols-12 lg:items-center">
                    <div class="lg:col-span-7">
                        <div class="inline-flex flex-wrap items-center gap-2 rounded-full border border-gold/40 bg-night/85 px-3.5 py-1 text-xs font-bold tracking-wider text-gold backdrop-blur-md mb-4">
                            <span class="h-2 w-2 rounded-full bg-harborTeal animate-ping"></span>
                            <span>{format!("嘉義縣布袋鎮 ↔ 台南市北門區 • {} 技術更新實裝", props.latest_version)}</span>
                        </div>

                        <h1 class="font-display text-5xl sm:text-7xl lg:text-8xl tracking-wide leading-none">
                            <span class="text-white gta-stroke">{"布袋風雲 "}</span>
                            <span class="text-transparent bg-clip-text bg-gradient-to-r from-sunset via-gold to-neonPink">{"BUDAI COAST"}</span>
                        </h1>
                        <p class="mt-2 text-xl sm:text-2xl font-black tracking-tight text-harborTeal">
                            {"雙主角海岸物語 • 1:1 開放世界網頁版 GTA"}
                        </p>
                        <p class="mt-4 text-sm sm:text-base text-gray-300 leading-relaxed max-w-2xl">
                            {"扮演「阿海」與「小嵐」雙主角，在橫跨 7.0km × 18.0km 的 1:1 嘉義布袋↔台南北門海岸世界自由探索。體驗真實手自排變速物理、96 輛避障車流 AI、2.35:1 電影過場任務與 /mp 多人連線！"}
                        </p>

                        <div class="mt-7 flex flex-wrap items-center gap-3.5">
                            <a href="https://budai-gta.ai.studio" target="_blank" rel="noopener noreferrer"
                               class="inline-flex items-center gap-2 rounded-xl bg-gradient-to-r from-gold to-sunset px-6 py-3.5 text-base font-black text-night shadow-xl hover:scale-[1.02] transition-transform">
                                <span>{"進入布袋鎮遊玩 (正式版)"}</span>
                            </a>
                            <a href="#updates"
                               class="inline-flex items-center gap-2 rounded-xl border border-harborTeal/50 bg-harborTeal/15 px-5 py-3.5 text-sm sm:text-base font-bold text-harborTeal backdrop-blur-md hover:bg-harborTeal/25 transition">
                                <span>{"查看更新日誌 & 許願"}</span>
                            </a>
                            <button type="button" onclick={props.on_open_cutscene.clone()}
                                    class="inline-flex items-center gap-2 rounded-xl border border-neonPink/50 bg-neonPink/15 px-4 py-3.5 text-sm font-bold text-neonPink backdrop-blur-md hover:bg-neonPink hover:text-white transition">
                                <span>{"2.35:1 電影過場"}</span>
                            </button>
                        </div>

                        <div class="mt-8 grid grid-cols-2 sm:grid-cols-4 gap-4 border-t border-white/15 pt-5 max-w-2xl">
                            <div><div class="font-display text-2xl sm:text-3xl text-gold">{"7×18 km"}</div><div class="text-xs text-gray-400">{"1:1 布袋↔北門實景"}</div></div>
                            <div><div class="font-display text-2xl sm:text-3xl text-harborTeal">{"96 輛"}</div><div class="text-xs text-gray-400">{"台式動態避障車流"}</div></div>
                            <div><div class="font-display text-2xl sm:text-3xl text-neonPink">{"60 FPS"}</div><div class="text-xs text-gray-400">{"3A 硬體 MSAA 引擎"}</div></div>
                            <div><div class="font-display text-2xl sm:text-3xl text-sunset">{"Rust + WASM"}</div><div class="text-xs text-gray-400">{"Axum + Yew 全端驅動"}</div></div>
                        </div>
                    </div>

                    <div class="lg:col-span-5">
                        <div class="glass-card neon-border rounded-2xl p-4 space-y-3">
                            <div class="flex items-center justify-between text-xs">
                                <span class="font-bold text-gold">{"實機遊戲主畫面預覽"}</span>
                                <span class="rounded bg-white/10 px-2 py-0.5 text-[11px] text-gray-300">{"budai-gta.ai.studio"}</span>
                            </div>
                            <div class="overflow-hidden rounded-xl border border-white/15">
                                <img src="assets/ingame-title.jpg" alt="布袋風雲實機標題畫面" class="w-full h-auto max-w-full object-cover" />
                            </div>
                            <div class="grid grid-cols-3 gap-2 pt-1">
                                <button type="button" onclick={set_pc}
                                        class={if *tier == "pc" { "rounded-xl border border-gold bg-gold/15 p-2.5 text-left" } else { "rounded-xl border border-white/15 bg-white/5 p-2.5 text-left hover:bg-white/10" }}>
                                    <div class="text-[11px] font-black text-gold">{"電腦旗艦 3A"}</div>
                                    <div class="text-[10px] text-gray-300">{"60FPS + MSAA"}</div>
                                </button>
                                <button type="button" onclick={set_tablet}
                                        class={if *tier == "tablet" { "rounded-xl border border-harborTeal bg-harborTeal/15 p-2.5 text-left" } else { "rounded-xl border border-white/15 bg-white/5 p-2.5 text-left hover:bg-white/10" }}>
                                    <div class="text-[11px] font-bold text-white">{"平板均衡高畫質"}</div>
                                    <div class="text-[10px] text-gray-400">{"1.5x 銳利解析"}</div>
                                </button>
                                <button type="button" onclick={set_mobile}
                                        class={if *tier == "mobile" { "rounded-xl border border-neonPink bg-neonPink/15 p-2.5 text-left" } else { "rounded-xl border border-white/15 bg-white/5 p-2.5 text-left hover:bg-white/10" }}>
                                    <div class="text-[11px] font-bold text-white">{"手機流暢觸控"}</div>
                                    <div class="text-[10px] text-gray-400">{"大尺寸虛擬盤"}</div>
                                </button>
                            </div>
                            <div class="rounded-xl bg-black/50 px-3.5 py-2.5 text-xs text-gray-300 border border-white/10">
                                {tier_desc}
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
