#[derive(Debug, Clone, Copy, Default)]
pub struct GamepadSnapshot {
    pub connected: bool,
    pub left_x: f32,
    pub left_y: f32,  // +1 = forward/up
    pub right_x: f32, // +1 = look right
    pub right_y: f32, // +1 = look up
    pub btn_south: bool,
    pub btn_east: bool,
    pub btn_west: bool,
    pub btn_north: bool,
    pub btn_lb: bool,
    pub btn_rb: bool,
    pub btn_lt: bool,
    pub btn_rt: bool,
    pub btn_back: bool,
    pub btn_start: bool,
    pub btn_l3: bool,
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_left: bool,
    pub dpad_right: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct GamepadFrame {
    pub connected: bool,
    pub just_connected: bool,
    pub move_x: f32,
    pub move_y: f32,
    pub look_x: f32,
    pub look_y: f32,
    pub sprint: bool,
    pub zoom: bool,
    pub interact: bool,
    pub back: bool,
    pub lantern: bool,
    pub journal: bool,
    pub help: bool,
    pub photo: bool,
    pub mute: bool,
    pub tab_prev: bool,
    pub tab_next: bool,
    pub lb_pressed: bool,
    pub rb_pressed: bool,
}

pub fn apply_radial_deadzone(x: f32, y: f32, deadzone: f32) -> (f32, f32) {
    let mag = x.hypot(y);
    if mag <= deadzone || mag < 1e-6 {
        return (0.0, 0.0);
    }
    let scaled = ((mag - deadzone) / (1.0 - deadzone)).clamp(0.0, 1.0);
    let factor = scaled / mag;
    (x * factor, y * factor)
}

pub fn apply_look_curve(x: f32, y: f32, deadzone: f32) -> (f32, f32) {
    let (dx, dy) = apply_radial_deadzone(x, y, deadzone);
    let mag = dx.hypot(dy);
    if mag < 1e-6 {
        return (0.0, 0.0);
    }
    let curved = mag.powf(1.65);
    let factor = curved / mag;
    (dx * factor, dy * factor)
}

pub struct GamepadManager {
    prev: GamepadSnapshot,
    announced_connect: bool,
    #[cfg(target_os = "macos")]
    mac: macos_gc::MacControllerState,
}

impl Default for GamepadManager {
    fn default() -> Self {
        Self::new()
    }
}

impl GamepadManager {
    pub fn new() -> Self {
        Self {
            prev: GamepadSnapshot::default(),
            announced_connect: false,
            #[cfg(target_os = "macos")]
            mac: macos_gc::MacControllerState::new(),
        }
    }

    pub fn poll(&mut self) -> GamepadFrame {
        let raw = self.poll_raw();
        let frame = self.diff(raw);
        self.prev = raw;
        frame
    }

    pub fn trigger_rumble(&self, duration_ms: u32, weak: f32, strong: f32) {
        #[cfg(target_arch = "wasm32")]
        {
            wasm_gp::rumble(duration_ms, weak, strong);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (duration_ms, weak, strong);
        }
    }

    fn diff(&mut self, curr: GamepadSnapshot) -> GamepadFrame {
        let just_connected = curr.connected && !self.announced_connect;
        if just_connected {
            self.announced_connect = true;
        }
        let edge = |now: bool, prev: bool| now && !prev;
        let (mx, my) = apply_radial_deadzone(curr.left_x, curr.left_y, 0.14);
        let (lx, ly) = apply_look_curve(curr.right_x, curr.right_y, 0.12);
        let lb_pressed = edge(curr.btn_lb, self.prev.btn_lb);
        let rb_pressed = edge(curr.btn_rb, self.prev.btn_rb);

        GamepadFrame {
            connected: curr.connected,
            just_connected,
            move_x: mx,
            move_y: my,
            look_x: lx,
            look_y: ly,
            sprint: curr.btn_rt || curr.btn_l3 || curr.btn_lb,
            zoom: curr.btn_lt,
            interact: edge(curr.btn_south, self.prev.btn_south),
            back: edge(curr.btn_east, self.prev.btn_east),
            lantern: edge(curr.btn_west, self.prev.btn_west),
            journal: edge(curr.btn_north, self.prev.btn_north)
                || edge(curr.btn_start, self.prev.btn_start),
            help: edge(curr.btn_back, self.prev.btn_back),
            photo: edge(curr.dpad_up, self.prev.dpad_up),
            mute: edge(curr.dpad_down, self.prev.dpad_down),
            tab_prev: edge(curr.dpad_left, self.prev.dpad_left) || lb_pressed,
            tab_next: edge(curr.dpad_right, self.prev.dpad_right) || rb_pressed,
            lb_pressed,
            rb_pressed,
        }
    }

    #[cfg(target_os = "macos")]
    fn poll_raw(&mut self) -> GamepadSnapshot {
        self.mac.poll()
    }

    #[cfg(target_arch = "wasm32")]
    fn poll_raw(&mut self) -> GamepadSnapshot {
        wasm_gp::poll()
    }

    #[cfg(all(not(target_os = "macos"), not(target_arch = "wasm32")))]
    fn poll_raw(&mut self) -> GamepadSnapshot {
        GamepadSnapshot::default()
    }
}

#[cfg(target_os = "macos")]
mod macos_gc {
    use super::GamepadSnapshot;
    use std::ffi::{c_char, c_void};

    type Id = *mut c_void;
    type Sel = *mut c_void;

    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> Id;
        fn sel_registerName(name: *const c_char) -> Sel;
        fn objc_msgSend();
    }

    #[link(name = "GameController", kind = "framework")]
    extern "C" {}

    #[inline]
    unsafe fn msg0_id(obj: Id, sel: Sel) -> Id {
        if obj.is_null() || sel.is_null() {
            return std::ptr::null_mut();
        }
        let f: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel)
    }

    #[inline]
    unsafe fn msg0_usize(obj: Id, sel: Sel) -> usize {
        if obj.is_null() || sel.is_null() {
            return 0;
        }
        let f: unsafe extern "C" fn(Id, Sel) -> usize = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel)
    }

    #[inline]
    unsafe fn msg0_f32(obj: Id, sel: Sel) -> f32 {
        if obj.is_null() || sel.is_null() {
            return 0.0;
        }
        let f: unsafe extern "C" fn(Id, Sel) -> f32 = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel)
    }

    #[inline]
    unsafe fn msg1_usize_id(obj: Id, sel: Sel, idx: usize) -> Id {
        if obj.is_null() || sel.is_null() {
            return std::ptr::null_mut();
        }
        let f: unsafe extern "C" fn(Id, Sel, usize) -> Id = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel, idx)
    }

    #[inline]
    unsafe fn sel(name: &[u8]) -> Sel {
        sel_registerName(name.as_ptr() as *const c_char)
    }

    pub struct MacControllerState {
        cls_gc_controller: Id,
        sel_controllers: Sel,
        sel_count: Sel,
        sel_object_at: Sel,
        sel_extended: Sel,
        sel_left_stick: Sel,
        sel_right_stick: Sel,
        sel_dpad: Sel,
        sel_x_axis: Sel,
        sel_y_axis: Sel,
        sel_value: Sel,
        sel_btn_a: Sel,
        sel_btn_b: Sel,
        sel_btn_x: Sel,
        sel_btn_y: Sel,
        sel_lb: Sel,
        sel_rb: Sel,
        sel_lt: Sel,
        sel_rt: Sel,
        sel_menu: Sel,
        sel_options: Sel,
        sel_l3: Sel,
    }

    impl MacControllerState {
        pub fn new() -> Self {
            unsafe {
                Self {
                    cls_gc_controller: objc_getClass(b"GCController\0".as_ptr() as *const c_char),
                    sel_controllers: sel(b"controllers\0"),
                    sel_count: sel(b"count\0"),
                    sel_object_at: sel(b"objectAtIndex:\0"),
                    sel_extended: sel(b"extendedGamepad\0"),
                    sel_left_stick: sel(b"leftThumbstick\0"),
                    sel_right_stick: sel(b"rightThumbstick\0"),
                    sel_dpad: sel(b"dpad\0"),
                    sel_x_axis: sel(b"xAxis\0"),
                    sel_y_axis: sel(b"yAxis\0"),
                    sel_value: sel(b"value\0"),
                    sel_btn_a: sel(b"buttonA\0"),
                    sel_btn_b: sel(b"buttonB\0"),
                    sel_btn_x: sel(b"buttonX\0"),
                    sel_btn_y: sel(b"buttonY\0"),
                    sel_lb: sel(b"leftShoulder\0"),
                    sel_rb: sel(b"rightShoulder\0"),
                    sel_lt: sel(b"leftTrigger\0"),
                    sel_rt: sel(b"rightTrigger\0"),
                    sel_menu: sel(b"buttonMenu\0"),
                    sel_options: sel(b"buttonOptions\0"),
                    sel_l3: sel(b"leftThumbstickButton\0"),
                }
            }
        }

        #[inline]
        unsafe fn axis_pair(&self, pad: Id, dpad_sel: Sel) -> (f32, f32) {
            let d = msg0_id(pad, dpad_sel);
            if d.is_null() {
                return (0.0, 0.0);
            }
            let x_in = msg0_id(d, self.sel_x_axis);
            let y_in = msg0_id(d, self.sel_y_axis);
            (msg0_f32(x_in, self.sel_value), msg0_f32(y_in, self.sel_value))
        }

        #[inline]
        unsafe fn btn(&self, pad: Id, btn_sel: Sel, threshold: f32) -> bool {
            let b = msg0_id(pad, btn_sel);
            if b.is_null() {
                return false;
            }
            msg0_f32(b, self.sel_value) > threshold
        }

        pub fn poll(&self) -> GamepadSnapshot {
            if self.cls_gc_controller.is_null() {
                return GamepadSnapshot::default();
            }
            unsafe {
                let arr = msg0_id(self.cls_gc_controller, self.sel_controllers);
                let count = msg0_usize(arr, self.sel_count);
                for i in 0..count {
                    let ctrl = msg1_usize_id(arr, self.sel_object_at, i);
                    let ext = msg0_id(ctrl, self.sel_extended);
                    if ext.is_null() {
                        continue;
                    }
                    let (lx, ly) = self.axis_pair(ext, self.sel_left_stick);
                    let (rx, ry) = self.axis_pair(ext, self.sel_right_stick);
                    let (dx, dy) = self.axis_pair(ext, self.sel_dpad);
                    return GamepadSnapshot {
                        connected: true,
                        left_x: lx,
                        left_y: ly,
                        right_x: rx,
                        right_y: ry,
                        btn_south: self.btn(ext, self.sel_btn_a, 0.5),
                        btn_east: self.btn(ext, self.sel_btn_b, 0.5),
                        btn_west: self.btn(ext, self.sel_btn_x, 0.5),
                        btn_north: self.btn(ext, self.sel_btn_y, 0.5),
                        btn_lb: self.btn(ext, self.sel_lb, 0.5),
                        btn_rb: self.btn(ext, self.sel_rb, 0.5),
                        btn_lt: self.btn(ext, self.sel_lt, 0.35),
                        btn_rt: self.btn(ext, self.sel_rt, 0.35),
                        btn_back: self.btn(ext, self.sel_options, 0.5),
                        btn_start: self.btn(ext, self.sel_menu, 0.5),
                        btn_l3: self.btn(ext, self.sel_l3, 0.5),
                        dpad_up: dy > 0.5,
                        dpad_down: dy < -0.5,
                        dpad_left: dx < -0.5,
                        dpad_right: dx > 0.5,
                    };
                }
            }
            GamepadSnapshot::default()
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_gp {
    use super::GamepadSnapshot;
    use wasm_bindgen::JsCast;

    pub fn poll() -> GamepadSnapshot {
        let Some(win) = web_sys::window() else {
            return GamepadSnapshot::default();
        };
        let Ok(list) = win.navigator().get_gamepads() else {
            return GamepadSnapshot::default();
        };
        for i in 0..list.length() {
            let val = list.get(i);
            if val.is_null() || val.is_undefined() {
                continue;
            }
            let Ok(gp) = val.dyn_into::<web_sys::Gamepad>() else {
                continue;
            };
            if !gp.connected() {
                continue;
            }
            let axes = gp.axes();
            let buttons = gp.buttons();
            let axis = |idx: u32| -> f32 {
                if idx < axes.length() {
                    axes.get(idx).as_f64().unwrap_or(0.0) as f32
                } else {
                    0.0
                }
            };
            let btn = |idx: u32, threshold: f32| -> bool {
                if idx >= buttons.length() {
                    return false;
                }
                let bv = buttons.get(idx);
                if let Ok(b) = bv.dyn_into::<web_sys::GamepadButton>() {
                    b.pressed() || b.value() as f32 > threshold
                } else {
                    false
                }
            };
            return GamepadSnapshot {
                connected: true,
                // Invert Y axes so +1 matches UP across native & web
                left_x: axis(0),
                left_y: -axis(1),
                right_x: axis(2),
                right_y: -axis(3),
                btn_south: btn(0, 0.5),
                btn_east: btn(1, 0.5),
                btn_west: btn(2, 0.5),
                btn_north: btn(3, 0.5),
                btn_lb: btn(4, 0.5),
                btn_rb: btn(5, 0.5),
                btn_lt: btn(6, 0.35),
                btn_rt: btn(7, 0.35),
                btn_back: btn(8, 0.5),
                btn_start: btn(9, 0.5),
                btn_l3: btn(10, 0.5),
                dpad_up: btn(12, 0.5),
                dpad_down: btn(13, 0.5),
                dpad_left: btn(14, 0.5),
                dpad_right: btn(15, 0.5),
            };
        }
        GamepadSnapshot::default()
    }

    pub fn rumble(duration_ms: u32, weak: f32, strong: f32) {
        let Some(win) = web_sys::window() else {
            return;
        };
        let Ok(list) = win.navigator().get_gamepads() else {
            return;
        };
        for i in 0..list.length() {
            let val = list.get(i);
            if val.is_null() || val.is_undefined() {
                continue;
            }
            let Ok(gp) = val.dyn_into::<web_sys::Gamepad>() else {
                continue;
            };
            if !gp.connected() {
                continue;
            }
            let Ok(act) = js_sys::Reflect::get(gp.as_ref(), &wasm_bindgen::JsValue::from_str("vibrationActuator")) else {
                continue;
            };
            if act.is_null() || act.is_undefined() {
                continue;
            }
            let Ok(play_fn) = js_sys::Reflect::get(&act, &wasm_bindgen::JsValue::from_str("playEffect")) else {
                continue;
            };
            if let Ok(f) = play_fn.dyn_into::<js_sys::Function>() {
                let opts = js_sys::Object::new();
                let _ = js_sys::Reflect::set(&opts, &"startDelay".into(), &0.into());
                let _ = js_sys::Reflect::set(&opts, &"duration".into(), &(duration_ms as f64).into());
                let _ = js_sys::Reflect::set(&opts, &"weakMagnitude".into(), &(weak.clamp(0.0, 1.0) as f64).into());
                let _ = js_sys::Reflect::set(&opts, &"strongMagnitude".into(), &(strong.clamp(0.0, 1.0) as f64).into());
                let _ = f.call2(&act, &"dual-rumble".into(), &opts);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadzone_and_curve_behave_cleanly() {
        assert_eq!(apply_radial_deadzone(0.08, -0.05, 0.14), (0.0, 0.0));
        let (x, y) = apply_radial_deadzone(1.0, 0.0, 0.14);
        assert!((x - 1.0).abs() < 1e-4 && y.abs() < 1e-4);

        let (mx, my) = apply_look_curve(0.5, 0.0, 0.12);
        assert!(mx > 0.1 && mx < 0.5 && my.abs() < 1e-5);
        assert_eq!(apply_look_curve(0.05, 0.05, 0.12), (0.0, 0.0));
    }

    #[test]
    fn edge_triggers_fire_once_per_press() {
        let mut mgr = GamepadManager::new();
        let down = GamepadSnapshot {
            connected: true,
            btn_south: true,
            btn_west: true,
            btn_lt: true,
            btn_rt: true,
            ..Default::default()
        };
        let f1 = mgr.diff(down);
        mgr.prev = down;
        assert!(f1.just_connected);
        assert!(f1.interact);
        assert!(f1.lantern);
        assert!(f1.zoom);
        assert!(f1.sprint);

        let f2 = mgr.diff(down);
        mgr.prev = down;
        assert!(!f2.just_connected);
        assert!(!f2.interact);
        assert!(!f2.lantern);
        assert!(f2.zoom);
        assert!(f2.sprint);

        let up = GamepadSnapshot { connected: true, ..Default::default() };
        let f3 = mgr.diff(up);
        mgr.prev = up;
        assert!(!f3.interact && !f3.zoom && !f3.sprint);

        let f4 = mgr.diff(down);
        assert!(f4.interact && !f4.just_connected);
    }
}
