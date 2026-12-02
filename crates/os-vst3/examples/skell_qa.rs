// SPDX-License-Identifier: GPL-3.0-or-later
// Place in crates/os-vst3/examples/skell_qa.rs on Skell Studio's actual source tree.
// Test-only CLI using the DAW's own VST3 host. This is not a GUI/physical device test.
use os_host::Library;
use std::{collections::HashSet, path::PathBuf, time::Instant};

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [bundle, rate, block, seconds, id] = args.as_slice() else {
        return Err("usage: skell_qa BUNDLE RATE BLOCK SECONDS CLASS_ID_OR_auto".into());
    };
    let rate: u32 = rate.parse().map_err(|_| "invalid rate")?;
    let block: usize = block.parse().map_err(|_| "invalid block")?;
    let seconds: u32 = seconds.parse().map_err(|_| "invalid duration")?;
    if !(8000..=192000).contains(&rate) || !(1..=4096).contains(&block) || !(1..=600).contains(&seconds) {
        return Err("workload outside allowed range".into());
    }
    let path = PathBuf::from(bundle).canonicalize().map_err(|e| e.to_string())?;
    println!("SCAN {}", path.display());
    let module = os_vst3::Module::load(&path)?;
    let classes: Vec<_> = module.plugins().iter().filter(|d| d.is_effect() && (id == "auto" || d.id.as_str() == id.as_str())).collect();
    if classes.len() != 1 { return Err("expected exactly one selected audio effect class".into()); }
    let desc = (*classes[0]).clone();
    println!("CREATE {} {}", desc.name, desc.id);
    let instance = module.clone().create(&desc.id)?;
    let mut p = instance.lock().map_err(|_| "poisoned plugin lock")?;
    if !p.activate(rate) { return Err("activation failed".into()); }
    let mut ids = HashSet::new();
    let mut selected = None;
    for i in 0..p.param_count() {
        let info = p.param_info(i).ok_or("missing parameter metadata")?;
        if !ids.insert(info.id) { return Err("duplicate parameter ID".into()); }
        if selected.is_none() && info.automatable && !info.read_only && !info.hidden && info.steps == 0 && !info.bypass {
            selected = Some(info.id);
        }
    }
    let param = selected.ok_or("no suitable continuous parameter (needs project-specific adapter)")?;
    let initial = p.param_value(param).ok_or("parameter read failed")?;
    let requested = if initial > 0.5 { 0.25 } else { 0.75 };
    if !p.set_param(param, requested) { return Err("parameter set failed".into()); }
    p.idle();
    let mut left = vec![0.0f32; block];
    let mut right = left.clone();
    let mut frame = 0u64;
    let mut calls = 0u64;
    let mut worst_us = 0.0f64;
    let mut peak = 0.0f32;
    let mut sum = 0.0f64;
    while frame < u64::from(rate) * u64::from(seconds) {
        let n = block.min((u64::from(rate)*u64::from(seconds)-frame) as usize);
        for i in 0..n {
            let t = (frame + i as u64) as f64 / f64::from(rate);
            let x = (0.12 * (std::f64::consts::TAU * 220.0 * t).sin() + 0.035 * (std::f64::consts::TAU * 1091.0 * t).sin()) as f32;
            left[i] = x; right[i] = -0.8*x;
        }
        let begin = Instant::now();
        p.process_fx(rate, &mut left[..n], &mut right[..n]);
        worst_us = worst_us.max(begin.elapsed().as_secs_f64()*1.0e6);
        for &x in left[..n].iter().chain(&right[..n]) {
            if !x.is_finite() { return Err("nonfinite output".into()); }
            peak = peak.max(x.abs()); sum += f64::from(x)*f64::from(x);
        }
        frame += n as u64; calls += 1;
        p.idle();
    }
    if sum <= 0.0 { return Err("silent output: requires explicit project fixture".into()); }
    let before = p.param_value(param).ok_or("parameter readback failed")?;
    if !before.is_finite() || (before-requested).abs() > 0.005 { return Err("parameter readback mismatch".into()); }
    let state = p.save_state().filter(|s| !s.is_empty()).ok_or("empty state")?;
    let latency = p.latency();
    drop(p); drop(instance);
    let next = module.clone().create(&desc.id)?;
    let mut q = next.lock().map_err(|_| "poisoned restored lock")?;
    if !q.activate(rate) { return Err("restored activation failed".into()); }
    if !q.set_param(param, if before > 0.5 {0.1} else {0.9}) { return Err("restore precondition failed".into()); }
    q.idle();
    if !q.load_state(&state) { return Err("state load failed".into()); }
    q.idle();
    let after = q.param_value(param).ok_or("restored parameter unavailable")?;
    if !after.is_finite() || (after-before).abs() > 0.005 { return Err("state recall mismatch".into()); }
    if q.latency() != latency { return Err("state latency mismatch".into()); }
    drop(q); drop(next); drop(module);
    println!("PASS host=skell-studio-os-vst3 rate={rate} block={block} frames={frame} callbacks={calls} parameters={} state_bytes={} recall_error={} latency={latency} peak={peak} worst_unpaced_us={worst_us}",ids.len(),state.len(),(after-before).abs());
    Ok(())
}
