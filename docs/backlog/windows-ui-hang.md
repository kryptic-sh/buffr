# The Windows UI thread hangs after the first frame

2026-09-21

HIGH: buffr 0.14.17 never became usable on a Windows 11 Pro desktop (AMD Radeon
RX 7900 XTX, driver 25.10.36, wgpu on Vulkan, default config, empty profile). No
re-try on a later release is recorded. Every launch went the same way:

1. CEF initializes, the first tab is created, wgpu picks the adapter and
   `composite_alpha=Opaque`, and the window gets focus.
2. About 5 s later the heartbeat reports "UI thread silent for >5s" and
   withholds pings.
3. At 8 s the supervisor kills the child and restarts it; on the third hang
   within 30 s it logs "refusing to restart" and exits 1.

The first launch took 11.5 s to connect the heartbeat pipe, the restarts 15 ms.
The last log line before each hang is the wgpu surface setup or the first
`WindowEvent::Focused`. CEF also logged
`AMD VideoProcessorGetOutputExtension failed` and a USB
`SetupDiGetDeviceProperty` error at every start; neither is known to matter.

Where the UI thread blocks is not known: the supervisor does not capture the
child's stderr, and nobody has run the app outside it. Next, in order:

- `$env:RUST_LOG="debug"; buffr-app 2>buffr-app.log` from a PowerShell prompt.
- `buffr --heartbeat-disable`, to tell a deadlock from a UI thread that is only
  slow to come back (a long first present, say).
- Another wgpu backend, to see whether the hang follows Vulkan. There is no
  switch: `render.rs` creates the instance with `wgpu::Backends::all()` and does
  not read `WGPU_BACKEND`, so this needs a build that does, or forces DX12.

Guess, unverified: `surface.get_current_texture()`, the one wgpu call left on
the UI thread, blocking on a swapchain image the driver never releases.

Related: the Windows supervisor paths only run in the field
([no tests on Windows](windows-macos-tests.md)), and the heartbeat pipe thread
([supervisor and pipes](windows-supervisor-and-pipes.md)).
