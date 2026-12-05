use crate::data::landmarks_list;
use yew::prelude::*;

#[function_component(MapSection)]
pub fn map_section() -> Html {
    let landmarks = landmarks_list();
    let active_cat = use_state(|| "all".to_string());
    let selected_id = use_state(|| "fish-market".to_string());

    let set_cat = |cat: &'static str| {
        let active_cat = active_cat.clone();
        Callback::from(move |_| active_cat.set(cat.to_string()))
    };

    let filtered: Vec<_> = landmarks
        .iter()
        .filter(|l| *active_cat == "all" || l.category == *active_cat)
        .collect();

    let current = landmarks
        .iter()
        .find(|l| l.id == *selected_id)
        .unwrap_or(&landmarks[0]);

    html! {
        <section id="map" class="bg-panel/40 border-y border-white/10 py-16">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
                <div class="flex flex-col md:flex-row md:items-end justify-between gap-4 mb-6">
                    <div>
                        <span class="text-xs font-bold uppercase tracking-widest text-harborTeal">{"1:1 BUDAI ↔ BEIMEN (7.0km × 18.0km)"}</span>
                        <h2 class="mt-1 text-3xl sm:text-4xl font-black text-white">{"布袋↔北門 1:1 實景據點導覽"}</h2>
                    </div>
                    <div class="flex flex-wrap gap-2">
                        <button type="button" onclick={set_cat("all")} class={if *active_cat == "all" { "rounded-lg bg-harborTeal px-3.5 py-2 text-xs font-bold text-night" } else { "rounded-lg bg-white/10 px-3.5 py-2 text-xs font-bold text-gray-300" }}>{"全部據點"}</button>
                        <button type="button" onclick={set_cat("harbor")} class={if *active_cat == "harbor" { "rounded-lg bg-harborTeal px-3.5 py-2 text-xs font-bold text-night" } else { "rounded-lg bg-white/10 px-3.5 py-2 text-xs font-bold text-gray-300" }}>{"布袋港區"}</button>
                        <button type="button" onclick={set_cat("coast")} class={if *active_cat == "coast" { "rounded-lg bg-harborTeal px-3.5 py-2 text-xs font-bold text-night" } else { "rounded-lg bg-white/10 px-3.5 py-2 text-xs font-bold text-gray-300" }}>{"鹽田教堂"}</button>
                        <button type="button" onclick={set_cat("beimen")} class={if *active_cat == "beimen" { "rounded-lg bg-harborTeal px-3.5 py-2 text-xs font-bold text-night" } else { "rounded-lg bg-white/10 px-3.5 py-2 text-xs font-bold text-gray-300" }}>{"北門南線"}</button>
                    </div>
                </div>

                <div class="grid gap-6 lg:grid-cols-12">
                    <div class="lg:col-span-7 grid gap-4 sm:grid-cols-2">
                        {
                            filtered.into_iter().map(|item| {
                                let is_sel = item.id == *selected_id;
                                let id_str = item.id.to_string();
                                let selected_id = selected_id.clone();
                                let onclick = Callback::from(move |_| selected_id.set(id_str.clone()));
                                html! {
                                    <button type="button" {onclick}
                                            class={if is_sel { "text-left rounded-xl p-4 border border-harborTeal bg-harborTeal/10 shadow-lg" } else { "text-left rounded-xl p-4 border border-white/10 bg-night/70 hover:border-white/30" }}>
                                        <div class="flex items-center justify-between gap-2 mb-1.5">
                                            <span class="rounded bg-white/10 px-2 py-0.5 text-[11px] font-bold text-harborTeal">{item.cat_label}</span>
                                            <span class="text-xs text-gold">{item.danger}</span>
                                        </div>
                                        <h3 class="text-base font-bold text-white">{item.name}</h3>
                                        <p class="mt-1 text-xs text-gray-400 truncate">{item.address}</p>
                                    </button>
                                }
                            }).collect::<Html>()
                        }
                    </div>

                    <div class="lg:col-span-5">
                        <div class="glass-card neon-border sticky top-24 rounded-2xl p-6 space-y-4">
                            <div class="flex items-center justify-between">
                                <span class="rounded-full bg-sunset/20 px-3 py-1 text-xs font-bold text-sunset">{current.cat_label}</span>
                                <span class="text-xs font-bold text-gray-400">{"危險度 "} <span class="text-gold">{current.danger}</span></span>
                            </div>
                            <div>
                                <h3 class="text-2xl font-black text-white">{current.name}</h3>
                                <p class="mt-1 text-xs text-harborTeal font-medium">{current.address}</p>
                            </div>
                            <div class="rounded-xl bg-black/40 p-4 border border-white/10 space-y-1.5">
                                <div class="text-xs font-bold text-gray-400">{"1:1 地圖實景設計"}</div>
                                <p class="text-sm text-gray-200 leading-relaxed">{current.real_info}</p>
                            </div>
                            <div class="rounded-xl bg-harborTeal/10 p-4 border border-harborTeal/25 space-y-1.5">
                                <div class="text-xs font-bold text-harborTeal">{"遊戲內任務與玩法"}</div>
                                <p class="text-sm text-gray-100 leading-relaxed">{current.game_role}</p>
                            </div>
                            <div class="flex items-center justify-between pt-2 border-t border-white/10 text-sm">
                                <span class="text-gray-400">{"主要獎勵"}</span>
                                <span class="font-bold text-gold">{current.reward}</span>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
