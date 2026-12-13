// worldsmith by worldsmithh - GPL-3.0-or-later + §7(b)
//
// Probe: can this host hold **two** shader-visible view heaps of 1,000,000
// descriptors each and bind both at once? That is what a two-heap layout
// (title view index split at 1,000,000) needs, and D3D12's resource binding
// tier 2 caps a *single* heap at D3D12_MAX_SHADER_VISIBLE_DESCRIPTOR_HEAP_SIZE_TIER_2.
// Nothing here touches the title: a device, two heaps, one command list.
//
// Run: cargo run --release -p larp-gpu --example two_heaps_probe

#![allow(unsafe_op_in_unsafe_fn)]

use windows::core::Interface;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;

fn main() {
    unsafe { run() }
}

unsafe fn run() {
    let factory: IDXGIFactory4 = match CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)) {
        Ok(f) => f,
        Err(e) => return println!("probe: no DXGI factory: {e}"),
    };

    // The discrete card, not whatever adapter sits at index 0.
    let mut chosen: Option<IDXGIAdapter1> = None;
    let mut i = 0u32;
    while let Ok(adapter) = factory.EnumAdapters1(i) {
        i += 1;
        if let Ok(desc) = adapter.GetDesc1() {
            let name: String = desc
                .Description
                .iter()
                .take_while(|c| **c != 0)
                .map(|c| char::from_u32(*c as u32).unwrap_or('?'))
                .collect();
            let dedicated = desc.DedicatedVideoMemory / (1 << 20);
            println!("probe: adapter {i:>2}: {name} ({dedicated} MB)");
            if chosen.is_none() && name.to_ascii_uppercase().contains("NVIDIA") {
                chosen = Some(adapter.clone());
            }
        }
    }
    let Some(adapter) = chosen else {
        return println!("probe: no NVIDIA adapter found");
    };

    let mut device: Option<ID3D12Device> = None;
    let unk = adapter.cast::<windows::core::IUnknown>().unwrap();
    let made = D3D12CreateDevice(Some(&unk), D3D_FEATURE_LEVEL_12_0, &mut device);
    let Some(device) = device else {
        return println!("probe: D3D12CreateDevice failed: {made:?}");
    };
    let mut opts = D3D12_FEATURE_DATA_D3D12_OPTIONS::default();
    let mut tier = 0u32;
    let cs = device.CheckFeatureSupport(
        D3D12_FEATURE_D3D12_OPTIONS,
        &mut opts as *mut _ as *mut core::ffi::c_void,
        core::mem::size_of::<D3D12_FEATURE_DATA_D3D12_OPTIONS>() as u32,
    );
    if cs.is_ok() {
        tier = opts.ResourceBindingTier.0 as u32;
    }
    println!("probe: device made, resource binding tier = {tier}");

    let inc = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
    println!(
        "probe: descriptor increment = {inc} bytes; 1,000,000 slots = {} MB",
        (inc as usize * 1_000_000) / (1 << 20)
    );

    let make = |count: u32| -> Result<ID3D12DescriptorHeap, windows::core::Error> {
        device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            NumDescriptors: count,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
            NodeMask: 0,
        })
    };

    // Ladder first, on a fresh descriptor budget: sizes above one million are
    // the question, and a heap made before them would answer it wrongly.
    let a = match make(1_000_000) {
        Ok(h) => {
            println!("probe: heap A of 1,000,000 -> OK");
            h
        }
        Err(e) => return println!("probe: heap A of 1,000,000 -> FAILED {e}"),
    };
    let b = match make(1_000_000) {
        Ok(h) => {
            println!("probe: heap B of 1,000,000 -> OK");
            h
        }
        Err(e) => return println!("probe: heap B of 1,000,000 -> FAILED {e}"),
    };
    match make(1_000_000) {
        Ok(_) => println!("probe: a third heap of 1,000,000 -> OK"),
        Err(e) => println!("probe: a third heap of 1,000,000 -> FAILED {e} (two is what we need)"),
    }

    // The ladder the layer tries, in the same order, plus the uncapped size.
    for cand in [1_050_000u32, 1_150_000, 1_300_000, 1_500_000, 1_245_184, 1 << 21] {
        match make(cand) {
            Ok(h) => {
                let mut desc = D3D12_DESCRIPTOR_HEAP_DESC::default();
                let _ = &mut desc;
                drop(h);
                println!("probe: ladder {cand} -> OK");
            }
            Err(e) => println!("probe: ladder {cand} -> FAILED {e}"),
        }
    }
    // Both at once on one command list: this is what a two-heap bind does.
    let cq: ID3D12CommandQueue = match device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
        Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
        ..Default::default()
    }) {
        Ok(q) => q,
        Err(e) => return println!("probe: no command queue: {e}"),
    };
    let allocator: ID3D12CommandAllocator =
        match device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT) {
            Ok(h) => h,
            Err(e) => return println!("probe: no allocator: {e}"),
        };
    let list: ID3D12GraphicsCommandList = match device.CreateCommandList(
        0,
        D3D12_COMMAND_LIST_TYPE_DIRECT,
        &allocator,
        None::<&ID3D12PipelineState>,
    ) {
        Ok(l) => l,
        Err(e) => return println!("probe: no command list: {e}"),
    };
    let heaps = [Some(a.clone()), Some(b.clone())];
    list.SetDescriptorHeaps(&heaps);
    println!("probe: SetDescriptorHeaps([A, B]) accepted");

    let ha = a.GetGPUDescriptorHandleForHeapStart();
    let hb = b.GetGPUDescriptorHandleForHeapStart();
    println!(
        "probe: GPU handles A=0x{:016X} B=0x{:016X} (span {} MB)",
        ha.ptr,
        hb.ptr,
        ha.ptr.abs_diff(hb.ptr) / (1 << 20)
    );

    let _ = list.Close();
    let queued = [Some(list.cast::<ID3D12CommandList>().unwrap())];
    let _ = cq.ExecuteCommandLists(&queued);
    println!(
        "probe: verdict: two 1,000,000-slot shader-visible heaps {}",
        if tier >= 2 {
            "ARE USABLE on this host"
        } else {
            "are NOT usable (tier below 2)"
        }
    );
    let _ = HMODULE::default();
    let _ = DXGI_FORMAT_R8G8B8A8_UNORM;
}
