//! How wgpu is set up: the graphics API on Windows, and no shaders AlbumCraft doesn't need.
//!
//! wgpu tries Vulkan, DirectX 12 and OpenGL by default and takes Vulkan when it is there. The
//! Vulkan driver of Intel's 7th-generation (and older) graphics, no longer fixed by Intel, crashes
//! inside `igvk64.dll` when the window is made (issue #32: HD Graphics 620 and 630, the program
//! ends at once with 0xc0000005). DirectX 12 works on those, so Windows uses it alone when it finds
//! a graphics adapter; otherwise (a virtual machine without one…) the usual choice stays.
//! `WGPU_BACKEND` (`vulkan`, `dx12`, `gl`) still picks one by hand.
//!
//! wgpu also compiles shaders of its own that check indirect draw calls. The Metal compiler of
//! old Intel graphics (Iris Pro) can fail on them, and then no window opens ("Parent device is
//! lost", issue #35).

/// Leave out wgpu's check of indirect draw and dispatch calls, on every platform: neither egui nor
/// AlbumCraft makes any. **Turn it back on if one is ever added.** `WGPU_VALIDATION_INDIRECT_CALL`
/// still decides when it is set.
pub fn skip_indirect_validation(options: &mut eframe::NativeOptions) {
    use eframe::egui_wgpu::{WgpuSetup, wgpu};
    let WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup else { return };
    let flags = &mut setup.instance_descriptor.flags;
    flags.remove(wgpu::InstanceFlags::VALIDATION_INDIRECT_CALL);
    *flags = flags.with_env();
}

/// On Windows, draw with DirectX 12 only when it has an adapter and `WGPU_BACKEND` is not set.
/// Does nothing on other platforms.
pub fn prefer_dx12_on_windows(options: &mut eframe::NativeOptions, trace: bool) {
    // compiled everywhere (so that every build checks it), run on Windows only
    if !cfg!(windows) || std::env::var_os("WGPU_BACKEND").is_some() {
        return;
    }
    only_dx12_if_present(options, trace);
}

/// DirectX 12 alone when it has an adapter: looked for without a window and without loading the
/// Vulkan driver.
fn only_dx12_if_present(options: &mut eframe::NativeOptions, trace: bool) {
    use eframe::egui_wgpu::{WgpuSetup, wgpu};
    let WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup else { return };
    let probe = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        flags: setup.instance_descriptor.flags,
        backend_options: setup.instance_descriptor.backend_options.clone(),
        memory_budget_thresholds: setup.instance_descriptor.memory_budget_thresholds,
        display: None,
    });
    let adapters = block_on(probe.enumerate_adapters(wgpu::Backends::DX12));
    if trace {
        eprintln!("DirectX 12 adapters: {:?}", adapters.iter().map(|a| a.get_info().name).collect::<Vec<_>>());
    }
    if !adapters.is_empty() {
        setup.instance_descriptor.backends = wgpu::Backends::DX12;
    }
}

/// Runs a future to its end on this thread (wgpu's native adapter list is ready at once).
fn block_on<F: std::future::Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indirect_calls_are_not_checked() {
        use eframe::egui_wgpu::{WgpuSetup, wgpu::InstanceFlags};
        let mut options = eframe::NativeOptions::default();
        let flags = |o: &eframe::NativeOptions| {
            let WgpuSetup::CreateNew(setup) = &o.wgpu_options.wgpu_setup else { panic!("a new setup by default") };
            setup.instance_descriptor.flags
        };
        let before = flags(&options);
        skip_indirect_validation(&mut options);
        let wanted = std::env::var_os("WGPU_VALIDATION_INDIRECT_CALL").is_some_and(|v| v != "0");
        assert_eq!(flags(&options).contains(InstanceFlags::VALIDATION_INDIRECT_CALL), wanted);
        // nothing else changes
        let but = |f: InstanceFlags| f - InstanceFlags::VALIDATION_INDIRECT_CALL;
        assert_eq!(but(flags(&options)), but(before));
    }

    #[test]
    fn without_directx_the_usual_backends_stay() {
        // no DirectX 12 off Windows: the probe finds nothing and changes nothing
        let mut options = eframe::NativeOptions::default();
        only_dx12_if_present(&mut options, false);
        let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &options.wgpu_options.wgpu_setup else { panic!("a new setup by default") };
        if !cfg!(windows) {
            assert_ne!(setup.instance_descriptor.backends, eframe::egui_wgpu::wgpu::Backends::DX12);
        }
    }
}
