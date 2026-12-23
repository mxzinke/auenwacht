/** How Chromium is started for WebGPU. */

/** On a real graphics chip without a window. */
export const hardware = [
  '--enable-unsafe-webgpu',
  '--enable-features=Vulkan',
  '--use-angle=vulkan',
  '--ignore-gpu-blocklist',
]
/** WebGPU painted by the processor, for machines without a graphics card. */
export const software = [
  '--enable-unsafe-webgpu',
  '--enable-features=Vulkan',
  '--use-vulkan=swiftshader',
  '--use-angle=swiftshader',
  '--use-webgpu-adapter=swiftshader',
  '--enable-unsafe-swiftshader',
  '--ignore-gpu-blocklist',
  '--disable-gpu-watchdog',
  // The page itself is painted faster without a pretended graphics card.
  '--disable-accelerated-2d-canvas',
  '--disable-gpu-rasterization',
]
