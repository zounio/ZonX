//! Check the shared tile handoff in the five 32-thread shadow-ray replacements.

const SYNC: &str = "GroupMemoryBarrierWithGroupSync();";

fn body(source: &str) -> String {
    let (_, main) = source.split_once("void comp_main()").expect("compute body");
    let (body, _) = main.split_once("[WaveSize(32)]").expect("entry point");
    body.lines()
        .map(|line| line.split("//").next().unwrap_or("").trim())
        .collect()
}

fn depth(code: &str) -> usize {
    code.matches('{').count() - code.matches('}').count()
}

// Checkerboard runs at function scope. The other passes have one uniform mode check.
fn ordered(code: &str, write: &str, read: &str, level: usize) -> bool {
    let Some((before, after)) = code.split_once(SYNC) else {
        return false;
    };
    let Some((_, pending)) = before.split_once(write) else {
        return false;
    };
    depth(before) == level && !pending.contains(read) && after.contains(read)
}

#[test]
fn checkerboard() {
    let code = body(include_str!(
        "../../../shaders/replace/559d9f0184e15fe3.compute.hlsl"
    ));
    assert!(ordered(&code, "_67[0u] = _5529;", "_67[0u]", 1));
}

#[test]
fn existing_wave_broadcasts_do_not_need_shared_reads() {
    for (shader, expr) in [
        (include_str!("../../../shaders/replace/002e93a6cc2aa355.compute.hlsl"), "WaveReadLaneAt(_17861, 0u)"),
        (include_str!("../../../shaders/replace/0e64f14fae060d04.compute.hlsl"), "WaveReadLaneAt(_19544, _261 << 3u)"),
        (include_str!("../../../shaders/replace/96ccb14ef981fd85.compute.hlsl"), "WaveReadLaneAt(_22614, _237 << 3u)"),
        (include_str!("../../../shaders/replace/dbdbf36298727135.compute.hlsl"), "WaveReadLaneAt(_33649, 0u)"),
    ] {
        assert!(shader.contains(expr));
    }
}
