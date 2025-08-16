// src/main.rs
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;
use std::thread::sleep;
use std::time::Duration;

use winapi::shared::minwindef::{UINT, DWORD, WPARAM, LPARAM, LRESULT, WORD};
use winapi::shared::windef::{POINT, HWND};
use winapi::um::winuser::{
    RegisterHotKey, UnregisterHotKey, GetMessageW, TranslateMessage, DispatchMessageW,
    SendInput, SetCursorPos, GetCursorPos, GetSystemMetrics, SetProcessDPIAware,
    WM_HOTKEY, MSG,
    INPUT, INPUT_u, INPUT_MOUSE, INPUT_KEYBOARD, MOUSEINPUT, KEYBDINPUT,
    MOUSEEVENTF_MOVE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    KEYEVENTF_KEYUP, VK_F1,
    SM_CXSCREEN, SM_CYSCREEN,
};

const MOD_NOREPEAT: u32 = 0x4000; // If your environment doesn't define it

/// Map screen pixel coords to SendInput absolute coords (0..65535)
fn to_absolute_coords(x: i32, y: i32) -> (i32, i32) {
    unsafe {
        let sx = GetSystemMetrics(SM_CXSCREEN) as i64;
        let sy = GetSystemMetrics(SM_CYSCREEN) as i64;
        // avoid division by zero
        let ax = if sx > 1 {
            ((x as i64 * 65535) / (sx - 1)) as i32
        } else {
            0
        };
        let ay = if sy > 1 {
            ((y as i64 * 65535) / (sy - 1)) as i32
        } else {
            0
        };
        (ax, ay)
    }
}

/// Send array of INPUT via SendInput, returning number actually sent
unsafe fn send_inputs(inputs: &mut [INPUT]) -> u32 {
    SendInput(inputs.len() as UINT, inputs.as_mut_ptr(), size_of::<INPUT>() as i32)
}

/// Click at screen pixel coordinate (x,y). Uses absolute SendInput so it usually works in games.
/// Restores cursor position afterwards.
unsafe fn click_at_screen(x: i32, y: i32, click_count: u32) {
    // save cursor
    let mut original: POINT = zeroed();
    if GetCursorPos(&mut original) == 0 {
        // failed to get cursor pos: proceed anyway
        eprintln!("Warning: GetCursorPos failed");
    }

    // Convert to absolute coords
    let (ax, ay) = to_absolute_coords(x, y);

    // Move cursor (absolute)
    let mut move_input: INPUT = zeroed();
    move_input.type_ = INPUT_MOUSE;
    // write into union
    *move_input.u.mi_mut() = MOUSEINPUT {
        dx: ax,
        dy: ay,
        mouseData: 0,
        dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
        time: 0,
        dwExtraInfo: 0,
    };

    if send_inputs(&mut [move_input]) == 0 {
        eprintln!("Warning: Move SendInput returned 0");
    }
    sleep(Duration::from_millis(8)); // small delay for stability

    for _ in 0..click_count {
        // left down (absolute)
        let mut down: INPUT = zeroed();
        down.type_ = INPUT_MOUSE;
        *down.u.mi_mut() = MOUSEINPUT {
            dx: ax,
            dy: ay,
            mouseData: 0,
            dwFlags: MOUSEEVENTF_LEFTDOWN | MOUSEEVENTF_ABSOLUTE,
            time: 0,
            dwExtraInfo: 0,
        };

        // left up (absolute)
        let mut up: INPUT = zeroed();
        up.type_ = INPUT_MOUSE;
        *up.u.mi_mut() = MOUSEINPUT {
            dx: ax,
            dy: ay,
            mouseData: 0,
            dwFlags: MOUSEEVENTF_LEFTUP | MOUSEEVENTF_ABSOLUTE,
            time: 0,
            dwExtraInfo: 0,
        };

        if send_inputs(&mut [down]) == 0 {
            eprintln!("Warning: Click down SendInput returned 0");
        }
        sleep(Duration::from_millis(10));
        if send_inputs(&mut [up]) == 0 {
            eprintln!("Warning: Click up SendInput returned 0");
        }

        // short pause between multiple clicks
        sleep(Duration::from_millis(60));
    }

    // restore cursor position
    SetCursorPos(original.x, original.y);
}

/// Send a single F1 key press (keydown + keyup)
unsafe fn send_f1() {
    // key down
    let mut kd: INPUT = zeroed();
    kd.type_ = INPUT_KEYBOARD;
    *kd.u.ki_mut() = KEYBDINPUT {
        wVk: VK_F1 as WORD,
        wScan: 0,
        dwFlags: 0,
        time: 0,
        dwExtraInfo: 0,
    };

    // key up
    let mut ku: INPUT = zeroed();
    ku.type_ = INPUT_KEYBOARD;
    *ku.u.ki_mut() = KEYBDINPUT {
        wVk: VK_F1 as WORD,
        wScan: 0,
        dwFlags: KEYEVENTF_KEYUP,
        time: 0,
        dwExtraInfo: 0,
    };

    if send_inputs(&mut [kd]) == 0 {
        eprintln!("Warning: F1 keydown SendInput returned 0");
    }
    sleep(Duration::from_millis(8));
    if send_inputs(&mut [ku]) == 0 {
        eprintln!("Warning: F1 keyup SendInput returned 0");
    }
}

fn main() {
    unsafe {
        // make our process DPI aware so pixel coords match screen
        let _ = SetProcessDPIAware();

        let hwnd: HWND = null_mut();

        // Register hotkeys (global). IDs 1..8 to match original
        let regs = [
            (1i32, 0u32, 'Q' as u32),
            (2i32, 0u32, 'W' as u32),
            (3i32, 0u32, 'E' as u32),
            (4i32, 0u32, 'R' as u32),
            (5i32, 0u32, '3' as u32),
            (6i32, 0u32, '4' as u32),
            (7i32, 0u32, '5' as u32),
            (8i32, 0u32, 'Y' as u32),
        ];

        for (id, mods, vk) in &regs {
            let ok = RegisterHotKey(hwnd, *id, (*mods | MOD_NOREPEAT) as UINT, *vk as UINT);
            if ok == 0 {
                eprintln!("RegisterHotKey failed for id={} vk={}", id, vk);
            }
        }

        println!("Hotkeys registered. Press Q/W/E/R/3/4/5/Y. Close the console window to exit.");

        // Base coords (screen pixels). 調整が必要ならここを編集してください。
        let base_x: i32 = 1387;
        let base_y: i32 = 1035;

        // Message loop
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) != 0 {
            if msg.message == WM_HOTKEY {
                let hot_id = msg.wParam as u32;
                match hot_id {
                    1 => {
                        // Q
                        click_at_screen(base_x, base_y, 1);
                    }
                    2 => {
                        // W
                        click_at_screen(base_x + 78, base_y, 1);
                    }
                    3 => {
                        // E
                        click_at_screen(base_x + 2 * 78, base_y, 1);
                    }
                    4 => {
                        // R
                        click_at_screen(base_x + 3 * 78, base_y, 1);
                    }
                    5 => {
                        // 3
                        click_at_screen(base_x + 78, base_y - 100, 1);
                    }
                    6 => {
                        // 4
                        click_at_screen(base_x + 2 * 78, base_y - 100, 1);
                    }
                    7 => {
                        // 5
                        click_at_screen(base_x + 3 * 78, base_y - 100, 1);
                    }
                    8 => {
                        // Y -> F1
                        send_f1();
                    }
                    _ => {}
                }
            }

            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // Unregister on exit
        for (id, _, _) in &regs {
            let _ = UnregisterHotKey(hwnd, *id);
        }
    }
}
