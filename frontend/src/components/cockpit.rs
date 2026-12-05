use gloo_timers::callback::Interval;
use yew::prelude::*;

#[function_component(CockpitSimulator)]
pub fn cockpit_simulator() -> Html {
    let engine_on = use_state(|| false);
    let rpm = use_state(|| 0.0_f64);
    let speed = use_state(|| 0.0_f64);
    let gear = use_state(|| 1_u8);
    let damage = use_state(|| 0_u8);
    let gas_held = use_state(|| false);

    {
        let engine_on = engine_on.clone();
        let rpm = rpm.clone();
        let speed = speed.clone();
        let gear = gear.clone();
        let gas_held = gas_held.clone();
        use_effect_with((engine_on.clone(), gas_held.clone(), gear.clone()), move |_| {
            let interval = Interval::new(80, move || {
                if !*engine_on {
                    return;
                }
                let current_rpm = *rpm;
                let current_spd = *speed;
                let g = *gear as f64;
                if *gas_held {
                    rpm.set((current_rpm + 380.0).min(7800.0));
                    speed.set((current_spd + 4.2).min(g * 36.0));
                } else {
                    rpm.set((current_rpm - 180.0).max(950.0));
                    speed.set((current_spd - 1.5).max(0.0));
                }
            });
            move || drop(interval)
        });
    }

    let toggle_ignition = {
        let engine_on = engine_on.clone();
        let rpm = rpm.clone();
        let speed = speed.clone();
        let damage = damage.clone();
        Callback::from(move |_| {
            if *damage == 2 {
                return;
            }
            if *engine_on {
                engine_on.set(false);
                rpm.set(0.0);
                speed.set(0.0);
            } else {
                engine_on.set(true);
                rpm.set(1100.0);
            }
        })
    };

    let gear_up = {
        let engine_on = engine_on.clone();
        let gear = gear.clone();
        let rpm = rpm.clone();
        Callback::from(move |_| {
            if *engine_on && *gear < 6 {
                gear.set(*gear + 1);
                rpm.set((*rpm * 0.68).max(1200.0));
            }
        })
    };

    let gear_down = {
        let engine_on = engine_on.clone();
        let gear = gear.clone();
        let rpm = rpm.clone();
        Callback::from(move |_| {
            if *engine_on && *gear > 1 {
                gear.set(*gear - 1);
                rpm.set((*rpm + 2100.0).min(7600.0));
            }
        })
    };

    let set_dmg = |lvl: u8| {
        let damage = damage.clone();
        let engine_on = engine_on.clone();
        let rpm = rpm.clone();
        let speed = speed.clone();
        Callback::from(move |_| {
            damage.set(lvl);
            if lvl == 2 {
                engine_on.set(false);
                rpm.set(0.0);
                speed.set(0.0);
            }
        })
    };

    let rpm_angle = -120.0 + (*rpm / 8000.0) * 240.0;
    let spd_angle = -120.0 + (*speed / 220.0) * 240.0;
    let panel_class = match *damage {
        1 => "grid gap-6 lg:grid-cols-12 items-center rounded-2xl bg-black/60 p-5 border border-white/10 shake-light",
        2 => "grid gap-6 lg:grid-cols-12 items-center rounded-2xl bg-black/60 p-5 border border-red-500/40 shake-heavy flicker-warn",
        _ => "grid gap-6 lg:grid-cols-12 items-center rounded-2xl bg-black/60 p-5 border border-white/10",
    };

    html! {
        <section id="cockpit" class="mx-auto max-w-7xl px-4 py-16 sm:px-6 lg:px-8">
            <div class="glass-card neon-border rounded-2xl p-6 sm:p-8">
                <div class="flex flex-col md:flex-row md:items-end justify-between gap-4 mb-6 pb-4 border-b border-white/10">
                    <div>
                        <span class="text-xs font-bold uppercase tracking-widest text-gold">{"FIRST-PERSON COCKPIT • v4.5 PHYSICS"}</span>
                        <h2 class="mt-1 text-2xl sm:text-3xl font-black text-white">{"第一人稱駕駛艙 & 戰損雙表盤模擬器"}</h2>
                    </div>
                    <div class="flex flex-wrap gap-2">
                        <button type="button" onclick={set_dmg(0)} class={if *damage == 0 { "rounded-lg bg-harborTeal px-3 py-1.5 text-xs font-bold text-night" } else { "rounded-lg bg-white/10 px-3 py-1.5 text-xs font-bold text-gray-300" }}>{"車況正常"}</button>
                        <button type="button" onclick={set_dmg(1)} class={if *damage == 1 { "rounded-lg bg-sunset px-3 py-1.5 text-xs font-bold text-white" } else { "rounded-lg bg-white/10 px-3 py-1.5 text-xs font-bold text-gray-300" }}>{"中度受損 (微震)"}</button>
                        <button type="button" onclick={set_dmg(2)} class={if *damage == 2 { "rounded-lg bg-red-600 px-3 py-1.5 text-xs font-bold text-white" } else { "rounded-lg bg-white/10 px-3 py-1.5 text-xs font-bold text-gray-300" }}>{"嚴重損壞 (熄火)"}</button>
                    </div>
                </div>

                <div class={panel_class}>
                    <div class="lg:col-span-7 flex flex-wrap items-center justify-center gap-6">
                        <div class="relative h-44 w-44 rounded-full border-4 border-white/15 bg-night flex flex-col items-center justify-center">
                            <svg viewBox="0 0 120 120" class="absolute inset-0 h-full w-full">
                                <circle cx="60" cy="60" r="52" fill="none" stroke="rgba(255,255,255,0.08)" stroke-width="6" />
                                <line x1="60" y1="60" x2="60" y2="18" stroke="#FF2A85" stroke-width="3" stroke-linecap="round"
                                      transform={format!("rotate({} 60 60)", rpm_angle)} />
                                <circle cx="60" cy="60" r="5" fill="#FFC857" />
                            </svg>
                            <div class="mt-14 text-center z-10">
                                <div class="font-mono text-lg font-black text-white">{(*rpm).round() as i32}</div>
                                <div class="text-[10px] text-gray-400">{"RPM x1"}</div>
                            </div>
                        </div>

                        <div class="flex flex-col items-center gap-2">
                            <div class="h-10 w-1.5 rounded-full bg-gold"></div>
                            <div class="rounded-xl border border-white/15 bg-panel px-5 py-2.5 text-center">
                                <div class="text-[10px] text-gray-400">{"當前檔位"}</div>
                                <div class="font-display text-4xl text-harborTeal leading-none mt-1">
                                    {if *engine_on { format!("{}", *gear) } else { "N".to_string() }}
                                </div>
                            </div>
                            if *damage == 2 {
                                <div class="rounded bg-red-500/20 border border-red-500/50 px-2.5 py-0.5 text-[10px] font-bold text-red-400">{"⚠ 引擎故障 / 斷電"}</div>
                            }
                        </div>

                        <div class="relative h-44 w-44 rounded-full border-4 border-white/15 bg-night flex flex-col items-center justify-center">
                            <svg viewBox="0 0 120 120" class="absolute inset-0 h-full w-full">
                                <circle cx="60" cy="60" r="52" fill="none" stroke="rgba(0,229,204,0.12)" stroke-width="6" />
                                <line x1="60" y1="60" x2="60" y2="18" stroke="#00E5CC" stroke-width="3" stroke-linecap="round"
                                      transform={format!("rotate({} 60 60)", spd_angle)} />
                                <circle cx="60" cy="60" r="5" fill="#FFC857" />
                            </svg>
                            <div class="mt-14 text-center z-10">
                                <div class="font-mono text-lg font-black text-harborTeal">{(*speed).round() as i32}</div>
                                <div class="text-[10px] text-gray-400">{"KM/H"}</div>
                            </div>
                        </div>
                    </div>

                    <div class="lg:col-span-5 space-y-3">
                        <button type="button" onclick={toggle_ignition}
                                class="w-full rounded-xl bg-gradient-to-r from-gold to-sunset py-3 text-xs font-black text-night hover:brightness-110 transition">
                            {if *engine_on { "熄火關閉引擎" } else { "點火發動引擎" }}
                        </button>
                        <button type="button"
                                onmousedown={let g = gas_held.clone(); Callback::from(move |_| g.set(true))}
                                onmouseup={let g = gas_held.clone(); Callback::from(move |_| g.set(false))}
                                onmouseleave={let g = gas_held.clone(); Callback::from(move |_| g.set(false))}
                                class="w-full rounded-xl border border-harborTeal/40 bg-harborTeal/15 py-3 text-xs font-black text-harborTeal active:bg-harborTeal active:text-night transition">
                            {"按住踩油門拉轉"}
                        </button>
                        <div class="grid grid-cols-2 gap-2.5">
                            <button type="button" onclick={gear_down} class="rounded-xl bg-white/10 py-2.5 text-xs font-bold text-white hover:bg-white/20">{"退檔 ([) 補油"}</button>
                            <button type="button" onclick={gear_up} class="rounded-xl bg-white/10 py-2.5 text-xs font-bold text-white hover:bg-white/20">{"進檔 (])"}</button>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
