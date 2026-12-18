#![cfg(all(windows, feature = "host"))]
use larp_shader::emit::{self, host::Host, validator::Validator};
use std::{fs, process::Command};
#[test]
#[ignore]
fn hf4_check_catalog() {
    let cache = fs::read(std::env::var_os("HF4_CATALOG").unwrap()).unwrap();
    let mut records = cache.strip_prefix(b"VICPSHD1").unwrap();
    let mut wanted = vec!["3e28ebd6128bd351", "3e7c51f5a390d0f0", "7f05ddab771799a9","46539424133f9b74","05ba183058112919","49f2638c5dde0b23",
        "0aed4662a44cdf61","36a631c57b93f93b","71961bdd346c45f8","a81de501c6f6ddcd","12277d3fe5b09f57","b55f324fb9f9fd51",
        "a1266cc7391ae0d6","a73284b60aa303ed","203f78efece5bbdf","4e69dc8770bf27fc"];
    emit::set_host_amd(true);
    emit::set_host_rdna(true);
    emit::set_rdna2_compute(true);
    emit::set_host_max_wave(64);
    emit::set_host_native16(true);
    emit::set_view_heap_limit(2097151);
    emit::set_view_title_limit(606782);
    let host = Host::new().unwrap();
    let mut validator = Validator::load(Validator::default_path().as_deref()).unwrap();
    while let Some((size, rest)) = records.split_first_chunk::<4>() {
        let (input, tail) = rest.split_at(u32::from_le_bytes(*size) as usize);
        records = tail;
        let hash = blake3::hash(input).to_hex();
        let id = &hash.as_str()[..16];
        let mesh = matches!(id, "42b6510162772158" | "63083c777948927a");
        if !wanted.contains(&id) && !mesh {continue;}
        let shader = emit::translate(input).unwrap();
        validator.validate(&mut shader.dxil.clone()).unwrap();
        if !mesh { let _pipeline = host.compute_pipeline(&shader).unwrap(); }
        let path = std::env::temp_dir().join(format!("hf4-{id}.dxil"));
        fs::write(&path, &shader.dxil).unwrap();
        let dump = Command::new(std::env::var_os("DXC").unwrap()).arg("-dumpbin").arg(&path).output().unwrap();
        assert!(dump.status.success());
        let asm = String::from_utf8(dump.stdout).unwrap();
        let dynamic: Vec<_> = asm.lines().filter(|l| l.contains("@dx.op.createHandleFromHeap(i32 218, i32 %")).collect();
        let marked = dynamic.iter().filter(|l| l.contains("i1 true)")).count();
        let barriers = asm.matches("call void @dx.op.barrier(").count();
        let first = asm.matches("call i32 @dx.op.waveReadLaneFirst").count();
        println!("{id} {marked}/{} nonuniform, {barriers} barriers, {first} first-lane reads",dynamic.len());
        if matches!(id,"3e28ebd6128bd351"|"3e7c51f5a390d0f0") {
            assert!(marked > 0 && marked == dynamic.len());
        }
        wanted.retain(|&s| s != id);
    }
    assert!(wanted.is_empty(),"{wanted:?}");
}
