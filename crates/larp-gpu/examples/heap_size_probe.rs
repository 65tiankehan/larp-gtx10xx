// worldsmith by worldsmithh - GPL-3.0-or-later + §7(b)
//
// Question: on this host, how many view slots can ONE shader-visible heap
// hold? The answer decides whether the retail title's 1,245,184 indices fit
// in one heap (no index split) or need two.
#![allow(unsafe_op_in_unsafe_fn)]

use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::Interface;

fn main() { unsafe { run() } }

unsafe fn run() {
    let factory: IDXGIFactory4 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).unwrap();
    let mut adapter: Option<IDXGIAdapter1> = None;
    let mut i = 0u32;
    while let Ok(a) = factory.EnumAdapters1(i) {
        i += 1;
        if let Ok(d) = a.GetDesc1() {
            let name: String = d.Description.iter().take_while(|c| **c != 0)
                .map(|c| char::from_u32(*c as u32).unwrap_or('?')).collect();
            if name.to_ascii_uppercase().contains("NVIDIA") { adapter = Some(a.clone()); }
        }
    }
    let adapter = adapter.unwrap();
    let unk = adapter.cast::<windows::core::IUnknown>().unwrap();
    let mut device: Option<ID3D12Device> = None;
    let _ = D3D12CreateDevice(Some(&unk), D3D_FEATURE_LEVEL_12_0, &mut device);
    let device = device.unwrap();
    let inc = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
    println!("increment {inc} B/slot");

    for cand in [1_245_184u32, 1_250_000, 1_300_000, 1_500_000, 1 << 21, 1_000_000] {
        let made: windows::core::Result<ID3D12DescriptorHeap> = device.CreateDescriptorHeap(
            &D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: cand,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            });
        match made {
            Ok(h) => {
                let gpu = h.GetGPUDescriptorHandleForHeapStart();
                println!("{cand:>9} -> OK  ({} MB, gpu 0x{:X})", (inc as usize * cand as usize) >> 20, gpu.ptr);
                drop(h);
            }
            Err(e) => println!("{cand:>9} -> FAILED {e}"),
        }
    }
}
