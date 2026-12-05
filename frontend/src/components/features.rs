use yew::prelude::*;

#[function_component(Features)]
pub fn features() -> Html {
    let tab = use_state(|| "controls");

    let set_tab = |name: &'static str| {
        let tab = tab.clone();
        Callback::from(move |_| tab.set(name))
    };

    html! {
        <section id="features" class="mx-auto max-w-7xl px-4 py-16 sm:px-6 lg:px-8">
            <div class="flex flex-col md:flex-row md:items-end justify-between gap-4 mb-8">
                <div>
                    <span class="text-xs font-bold uppercase tracking-widest text-harborTeal">{"GAMEPLAY & CONTENT ENCYCLOPEDIA"}</span>
                    <h2 class="mt-1 text-3xl sm:text-4xl font-black text-white">{"遊戲玩法與內容大全：裡面有什麼？"}</h2>
                </div>
                <div class="flex flex-wrap gap-2">
                    <button type="button" onclick={set_tab("controls")}
                            class={if *tab == "controls" { "rounded-xl bg-gradient-to-r from-sunset to-neonPink px-4 py-2 text-xs font-black text-white" } else { "rounded-xl bg-white/10 px-4 py-2 text-xs font-bold text-gray-300 hover:bg-white/20" }}>
                        {"操作與核心玩法"}
                    </button>
                    <button type="button" onclick={set_tab("world")}
                            class={if *tab == "world" { "rounded-xl bg-gradient-to-r from-sunset to-neonPink px-4 py-2 text-xs font-black text-white" } else { "rounded-xl bg-white/10 px-4 py-2 text-xs font-bold text-gray-300 hover:bg-white/20" }}>
                        {"1:1 地圖與號誌"}
                    </button>
                    <button type="button" onclick={set_tab("vehicles")}
                            class={if *tab == "vehicles" { "rounded-xl bg-gradient-to-r from-sunset to-neonPink px-4 py-2 text-xs font-black text-white" } else { "rounded-xl bg-white/10 px-4 py-2 text-xs font-bold text-gray-300 hover:bg-white/20" }}>
                        {"96 輛車流與物理"}
                    </button>
                    <button type="button" onclick={set_tab("missions")}
                            class={if *tab == "missions" { "rounded-xl bg-gradient-to-r from-sunset to-neonPink px-4 py-2 text-xs font-black text-white" } else { "rounded-xl bg-white/10 px-4 py-2 text-xs font-bold text-gray-300 hover:bg-white/20" }}>
                        {"任務與 /mp 連線"}
                    </button>
                </div>
            </div>

            <div class="glass-card neon-border rounded-2xl p-6 sm:p-8">
                {
                    match *tab {
                        "world" => html! {
                            <div class="grid gap-6 md:grid-cols-3 text-sm text-gray-300">
                                <div class="rounded-xl bg-black/40 p-5 border border-white/10">
                                    <div class="text-xs font-bold text-gold mb-1">{"7.0km × 18.0km"}</div>
                                    <h4 class="text-lg font-black text-white mb-2">{"1:1 布袋↔北門海岸線"}</h4>
                                    <p>{"從過溝出發，經布袋漁市／商港、高跟鞋教堂、洲南鹽場、好美里，一路南下至南鯤鯓、水晶教堂與井仔腳鹽田。"}</p>
                                </div>
                                <div class="rounded-xl bg-black/40 p-5 border border-white/10">
                                    <div class="text-xs font-bold text-harborTeal mb-1">{"台 17 線 · 台 61 線"}</div>
                                    <h4 class="text-lg font-black text-white mb-2">{"四線道幹道與 20 條匝道"}</h4>
                                    <p>{"台 17 線、中山路／縣道 172、商港大道升級四線道中央分隔島與路緣街屋；台 61 線設雙側獨立 6.6m 單線交流道與高空深綠路牌。"}</p>
                                </div>
                                <div class="rounded-xl bg-black/40 p-5 border border-white/10">
                                    <div class="text-xs font-bold text-neonPink mb-1">{"深夜閃光黃燈"}</div>
                                    <h4 class="text-lg font-black text-white mb-2">{"雙面號誌與 AI 路人"}</h4>
                                    <p>{"紅綠燈依綠 12s／黃 3s／全紅 2s 循環並附 20s 倒數；深夜 22:00–05:00 自動轉閃光黃燈。AI 路人還會看手機、伸懶腰與仰望天空。"}</p>
                                </div>
                            </div>
                        },
                        "vehicles" => html! {
                            <div class="grid gap-6 md:grid-cols-2 items-center">
                                <div class="space-y-3">
                                    <h3 class="text-xl font-black text-white">{"96 輛多元台式交通車流 & 避障變道 AI"}</h3>
                                    <p class="text-sm text-gray-300">{"包含附車頂燈箱台式小黃計程車、載箱外送機車、冷凍宅配貨卡、都會休旅 SUV、西濱 GT 跑車，以及 Toyota Altis/Camry、Nissan Sentra/Teana/Tiida 5D 國產街車。"}</p>
                                    <p class="text-sm text-gray-300">{"NPC 車輛會主動偵測靜止障礙與行人並自動評估 4 線道／2 線道變道繞行，同時支援真實手自排齒比、引擎煞車阻力與排氣管回火聲浪。"}</p>
                                </div>
                                <div class="grid grid-cols-2 gap-3">
                                    <img src="assets/truck-drift.jpg" alt="藍色發財車甩尾" class="rounded-xl border border-white/15 w-full h-auto object-cover" />
                                    <img src="assets/protagonist-scooter.jpg" alt="主角與復古機車" class="rounded-xl border border-white/15 w-full h-auto object-cover" />
                                </div>
                            </div>
                        },
                        "missions" => html! {
                            <div class="grid gap-6 md:grid-cols-3 text-sm text-gray-300">
                                <div class="rounded-xl bg-black/40 p-5 border border-white/10">
                                    <h4 class="text-lg font-black text-white mb-2">{"互動式現場差事"}</h4>
                                    <p>{"外送、計程車、貨運與「布袋戲偶急送登台」改為現場長按 E 卸貨點交／裝櫃／干擾海巡信標，或按 H 鳴笛迎客、按 E 拍照蒐證。"}</p>
                                </div>
                                <div class="rounded-xl bg-black/40 p-5 border border-white/10">
                                    <h4 class="text-lg font-black text-white mb-2">{"/mp 線上多人連線"}</h4>
                                    <p>{"啟動預設離線單人 60FPS 流暢遊玩，隨時點開連線大廳自建或加入好友房間，支援同房飆車、名牌同步與即時聊天。"}</p>
                                </div>
                                <div class="rounded-xl bg-black/40 p-5 border border-white/10">
                                    <h4 class="text-lg font-black text-white mb-2">{"2.35:1 電影過場"}</h4>
                                    <p>{"主線章節推進與任務交接自動播放 2.35:1 寬銀幕多機位運鏡過場並附字幕，播片期間自動暫停倒數計時。"}</p>
                                </div>
                            </div>
                        },
                        _ => html! {
                            <div class="grid gap-6 md:grid-cols-2">
                                <div class="space-y-2.5 text-sm">
                                    <div class="flex justify-between rounded-xl bg-black/40 px-4 py-2.5 border border-white/10"><span>{"切換手自排 / 手動進退檔"}</span><span class="font-mono text-gold font-bold">{"G / [ ] 或 , ."}</span></div>
                                    <div class="flex justify-between rounded-xl bg-black/40 px-4 py-2.5 border border-white/10"><span>{"現場卸貨 / 裝櫃 / 干擾信標 / 拍照"}</span><span class="font-mono text-harborTeal font-bold">{"長按 E 鍵"}</span></div>
                                    <div class="flex justify-between rounded-xl bg-black/40 px-4 py-2.5 border border-white/10"><span>{"鳴笛迎客 / 高空切換阿海與小嵐"}</span><span class="font-mono text-neonPink font-bold">{"H 鍵 / V 鍵"}</span></div>
                                    <div class="flex justify-between rounded-xl bg-black/40 px-4 py-2.5 border border-white/10"><span>{"5 頻道電台 / 工具輪 / 時段 / 天氣"}</span><span class="font-mono text-white font-bold">{"R / Tab(Q) / T / Y"}</span></div>
                                </div>
                                <div class="rounded-xl bg-white/5 p-5 border border-white/10 space-y-2 text-sm text-gray-300">
                                    <h4 class="text-lg font-black text-white">{"雙主角「阿海」與「小嵐」"}</h4>
                                    <p>{"按 V 鍵可觸發 GTA 經典高空俯衝鏡頭切換主角，穿梭嘉義布袋與台南北門海岸完成主線與支線差事。"}</p>
                                    <p>{"手機與平板版會自動隱藏冗餘文字，並在駕駛時提供大尺寸虛擬方向盤、油門煞車踏板與觸控撬鎖／破窗偷車。"}</p>
                                </div>
                            </div>
                        }
                    }
                }
            </div>
        </section>
    }
}
