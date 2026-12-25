#![allow(unexpected_cfgs)]

use foreign_types::{ForeignType, ForeignTypeRef};
use objc::runtime::{Class, Object, BOOL, NO};
use objc::{msg_send, sel, sel_impl};

#[link(name = "MetalFX", kind = "framework")]
extern "C" {}

// MTLFXSpatialScalerColorProcessingModePerceptual = 0
const MTLFX_COLOR_MODE_PERCEPTUAL: isize = 0;

pub struct MetalFxSpatial {
    queue: metal::CommandQueue,
    scaler: *mut Object,
    pub in_w: u32,
    pub in_h: u32,
    pub out_w: u32,
    pub out_h: u32,
}

unsafe impl Send for MetalFxSpatial {}
unsafe impl Sync for MetalFxSpatial {}

impl MetalFxSpatial {
    pub fn new(
        device: &wgpu::Device,
        in_w: u32,
        in_h: u32,
        out_w: u32,
        out_h: u32,
        mtl_pixel_format: usize,
    ) -> Option<Self> {
        if in_w >= out_w || in_h >= out_h || in_w < 64 || in_h < 64 {
            return None;
        }
        let mtl_dev = unsafe {
            device.as_hal::<wgpu::hal::api::Metal, _, _>(|d| {
                d.map(|d| d.raw_device().lock().clone())
            })?
        };
        let queue = mtl_dev.new_command_queue();

        objc::rc::autoreleasepool(|| unsafe {
            let cls = Class::get("MTLFXSpatialScalerDescriptor")?;
            let dev_ptr = mtl_dev.as_ptr() as *mut Object;
            let supported: BOOL = msg_send![cls, supportsDevice: dev_ptr];
            if supported == NO {
                log::warn!("MetalFX SpatialScaler not supported on this GPU");
                return None;
            }
            let desc: *mut Object = msg_send![cls, new];
            if desc.is_null() {
                return None;
            }
            let _: () = msg_send![desc, setColorTextureFormat: mtl_pixel_format];
            let _: () = msg_send![desc, setOutputTextureFormat: mtl_pixel_format];
            let _: () = msg_send![desc, setInputWidth: in_w as usize];
            let _: () = msg_send![desc, setInputHeight: in_h as usize];
            let _: () = msg_send![desc, setOutputWidth: out_w as usize];
            let _: () = msg_send![desc, setOutputHeight: out_h as usize];
            let _: () = msg_send![desc, setColorProcessingMode: MTLFX_COLOR_MODE_PERCEPTUAL];

            let scaler: *mut Object = msg_send![desc, newSpatialScalerWithDevice: dev_ptr];
            let _: () = msg_send![desc, release];
            if scaler.is_null() {
                log::warn!("Failed to create MTLFXSpatialScaler ({in_w}x{in_h} -> {out_w}x{out_h})");
                return None;
            }
            Some(Self {
                queue,
                scaler,
                in_w,
                in_h,
                out_w,
                out_h,
            })
        })
    }

    pub fn required_usages(&self) -> (usize, usize) {
        objc::rc::autoreleasepool(|| unsafe {
            let color_usage: usize = msg_send![self.scaler, colorTextureUsage];
            let output_usage: usize = msg_send![self.scaler, outputTextureUsage];
            (color_usage, output_usage)
        })
    }

    pub fn upscale(&self, src: &wgpu::Texture, dst: &wgpu::Texture) {
        let src_ptr = unsafe {
            src.as_hal::<wgpu::hal::api::Metal, _, _>(|t| {
                t.map(|t| t.raw_handle().as_ptr() as *mut Object)
            })
        };
        let dst_ptr = unsafe {
            dst.as_hal::<wgpu::hal::api::Metal, _, _>(|t| {
                t.map(|t| t.raw_handle().as_ptr() as *mut Object)
            })
        };
        let (Some(src_ptr), Some(dst_ptr)) = (src_ptr, dst_ptr) else {
            return;
        };

        objc::rc::autoreleasepool(|| unsafe {
            let _: () = msg_send![self.scaler, setColorTexture: src_ptr];
            let _: () = msg_send![self.scaler, setOutputTexture: dst_ptr];
            let _: () = msg_send![self.scaler, setInputContentWidth: self.in_w as usize];
            let _: () = msg_send![self.scaler, setInputContentHeight: self.in_h as usize];

            let cmd_buf = self.queue.new_command_buffer();
            let cb_ptr = cmd_buf.as_ptr() as *mut Object;
            let _: () = msg_send![self.scaler, encodeToCommandBuffer: cb_ptr];
            cmd_buf.commit();
            cmd_buf.wait_until_completed();
            if cmd_buf.status() != metal::MTLCommandBufferStatus::Completed {
                log::warn!("MetalFX command buffer status: {:?}", cmd_buf.status());
            }
        });
    }
}

impl Drop for MetalFxSpatial {
    fn drop(&mut self) {
        if !self.scaler.is_null() {
            objc::rc::autoreleasepool(|| unsafe {
                let _: () = msg_send![self.scaler, release];
            });
            self.scaler = std::ptr::null_mut();
        }
    }
}
