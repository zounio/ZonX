#![cfg(all(windows, feature = "host"))]
use larp_shader::emit::{self, validator::Validator};
use std::fs;
#[test]
#[ignore]
fn hf4_barriers() {
    let source=std::env::var_os("HF4_CATALOG").unwrap();
    let cache=fs::read(&source).unwrap();
    let ids=fs::read_to_string(std::path::Path::new(&source).parent().unwrap().parent().unwrap().join("hashes.txt")).unwrap();
    let ids: std::collections::HashSet<_>=ids.lines().collect();
    emit::set_host_amd(true);
    emit::set_host_rdna(true);
    emit::set_host_max_wave(64);
    emit::set_host_native16(true);
    emit::set_view_heap_limit(2097151);
    emit::set_view_title_limit(606782);
    let mut validator=Validator::load(Validator::default_path().as_deref()).unwrap();
    let mut records=cache.strip_prefix(b"VICPSHD1").unwrap();
    let mut checks=0;
    let mut changed=0;
    let mut errors=vec![];
    while let Some((size,rest))=records.split_first_chunk::<4>() {
        let (input,tail)=rest.split_at(u32::from_le_bytes(*size) as usize);
        records=tail;

        let hash=blake3::hash(input).to_hex();
        let id=&hash.as_str()[..16];
        let mesh=matches!(id,"63083c777948927a"|"42b6510162772158");
        if !ids.contains(id) && !mesh {continue;}
        let c=larp_shader::Container::parse(input).unwrap();
        let dxil=c.part(larp_shader::FourCC::DXIL).unwrap();
        let Ok(programs)=larp_shader::native_programs(dxil.data) else {continue};
        if !programs.iter().any(|p| p.code.chunks_exact(4).any(|s| s==[0,0,0x8a,0xbf])) {continue;}
        emit::set_rdna2_compute(false);
        let before=emit::translate(input);
        emit::set_rdna2_compute(true);
        let after=emit::translate(input);
        if after.is_err() && before.is_err(){println!("both profiles skip {id}");continue;}
        let mut dxil=after.unwrap().dxil;
        checks+=1;
        if before.as_ref().is_ok_and(|s| s.dxil!=dxil) {changed+=1;}
        if let Err(e)=validator.validate(&mut dxil) {
            if let Ok(mut old)=before && validator.validate(&mut old.dxil).is_err(){println!("existing validator failure {id}");continue;}
            errors.push(id.to_owned());
            println!("HF4 FAIL {id} {e:?}");
        } else if mesh || checks%20==0 {println!("pass {id} ({checks})");}
    }
    println!("validated {checks} candidates, {changed} changed, new failures {errors:?}");
    assert!(checks>0 && errors.is_empty());
}
