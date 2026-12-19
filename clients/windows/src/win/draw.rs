//! Draw overlay on Windows: shapes, ink and the answer card on a layered
//! window above the screen (docs/draw.md). Never posts input; the overlay
//! is click-through except when the user interacts with a drawing.
//!
//! The overlay is a per-monitor DPI-aware layered window covering the
//! virtual screen. Shapes are drawn with GDI; the window is transparent
//! where nothing is drawn (layered with per-pixel alpha).

use std::collections::HashMap;

use freefall_client_core::lines::{DrawCommand, DrawShape};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    Ellipse, FillRect, FrameRect, LineTo, MoveToEx, Rectangle, HDC, HBRUSH, HPEN, HGDIOBJ, CreateSolidBrush,
    CreatePen, DeleteObject, SelectObject, GetDC, ReleaseDC, SetBkMode, TRANSPARENT, RGB,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, PostQuitMessage, RegisterClassW,
    SetLayeredWindowAttributes, ShowWindow, TranslateMessage, UpdateLayeredWindow, WS_EX_LAYERED,
    WS_EX_TRANSPARENT, WS_EX_TOPMOST, WS_POPUP, SW_SHOW, CW_USEDEFAULT, LWA_COLORKEY, GWL_STYLE,
    GetWindowLongW, SetWindowLongW, WS_VISIBLE,
};
use windows::core::{w, PCWSTR};

/// A drawing on the overlay.
#[derive(Debug, Clone)]
pub struct Drawing {
    pub id: String,
    pub shape: DrawShape,
    pub nums: Vec<i64>,
    pub text: Option<String>,
    pub color: Option<String>,
    pub keep: bool,
    pub width: Option<u32>,
}

/// The overlay window and its drawings.
pub struct DrawOverlay {
    hwnd: HWND,
    drawings: HashMap<String, Drawing>,
    next_id: u32,
    /// The window class name.
    class_name: Vec<u16>,
}

impl DrawOverlay {
    /// Create the overlay window covering the virtual screen.
    pub fn new() -> Result<Self, String> {
        let class_name: Vec<u16> = "FreefallDrawOverlay\0".encode_utf16().collect();
        let instance = unsafe { GetModuleHandleW(PCWSTR::null()) }.ok();

        // Register the window class
        let wc = windows::Win32::UI::WindowsAndMessaging::WNDCLASSEXW {
            cbSize: std::mem::size_of::<windows::Win32::UI::WindowsAndMessaging::WNDCLASSEXW>() as u32,
            style: windows::Win32::UI::WindowsAndMessaging::CS_HREDRAW
                | windows::Win32::UI::WindowsAndMessaging::CS_VREDRAW,
            lpfnWndProc: Some(Self::wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: Default::default(),
            hCursor: Default::default(),
            hbrBackground: Default::default(),
            lpszMenuName: PCWSTR::null(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hIconSm: Default::default(),
        };
        unsafe {
            if RegisterClassW(&wc) == 0 {
                return Err("Failed to register overlay window class".into());
            }
        }

        // Get the virtual screen dimensions
        let (screen_x, screen_y, screen_cx, screen_cy) = unsafe {
            (
                windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
                    windows::Win32::UI::WindowsAndMessaging::SM_XVIRTUALSCREEN,
                ),
                windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
                    windows::Win32::UI::WindowsAndMessaging::SM_YVIRTUALSCREEN,
                ),
                windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
                    windows::Win32::UI::WindowsAndMessaging::SM_CXVIRTUALSCREEN,
                ),
                windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
                    windows::Win32::UI::WindowsAndMessaging::SM_CYVIRTUALSCREEN,
                ),
            )
        };

        // Create the layered window
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST,
                PCWSTR(class_name.as_ptr()),
                PCWSTR::null(),
                WS_POPUP,
                screen_x,
                screen_y,
                screen_cx,
                screen_cy,
                None,
                None,
                instance,
                None,
            )
        };
        if hwnd.0 == 0 {
            return Err("Failed to create overlay window".into());
        }

        // Make it transparent to clicks (click-through)
        unsafe {
            let style = GetWindowLongW(hwnd, GWL_STYLE);
            SetWindowLongW(hwnd, GWL_STYLE, style | WS_VISIBLE);
            SetLayeredWindowAttributes(hwnd, RGB(0, 0, 0), 255, LWA_COLORKEY);
            ShowWindow(hwnd, SW_SHOW);
        }

        Ok(Self {
            hwnd,
            drawings: HashMap::new(),
            next_id: 1,
            class_name,
        })
    }

    /// Window procedure for the overlay.
    extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    /// Add or replace a drawing.
    pub fn add(&mut self, draw: &DrawCommand) -> Result<(), String> {
        let id = draw.id.clone().unwrap_or_else(|| {
            let id = format!("d{}", self.next_id);
            self.next_id += 1;
            id
        });
        let drawing = Drawing {
            id: id.clone(),
            shape: draw.shape,
            nums: draw.nums.clone(),
            text: draw.text.clone(),
            color: draw.color.clone(),
            keep: draw.keep,
            width: draw.width,
        };
        self.drawings.insert(id, drawing);
        self.render()?;
        Ok(())
    }

    /// Erase a drawing by @id.
    pub fn erase(&mut self, id: &str) -> bool {
        let removed = self.drawings.remove(id).is_some();
        if removed {
            let _ = self.render();
        }
        removed
    }

    /// Clear all drawings.
    pub fn clear(&mut self) {
        self.drawings.clear();
        let _ = self.render();
    }

    /// Render all drawings to the overlay window.
    pub fn render(&self) -> Result<(), String> {
        if self.drawings.is_empty() {
            // Clear the overlay
            unsafe {
                let hdc = GetDC(self.hwnd);
                if !hdc.is_invalid() {
                    let rect = RECT {
                        left: 0,
                        top: 0,
                        right: 1920,
                        bottom: 1080,
                    };
                    FillRect(hdc, &rect, HBRUSH::default());
                    ReleaseDC(self.hwnd, hdc);
                }
            }
            return Ok(());
        }

        unsafe {
            let hdc = GetDC(self.hwnd);
            if hdc.is_invalid() {
                return Err("Failed to get device context".into());
            }
            SetBkMode(hdc, TRANSPARENT);

            for drawing in self.drawings.values() {
                self.render_drawing(hdc, drawing);
            }

            ReleaseDC(self.hwnd, hdc);
        }
        Ok(())
    }

    /// Render a single drawing.
    unsafe fn render_drawing(&self, hdc: HDC, drawing: &Drawing) {
        let color = parse_color(drawing.color.as_deref().unwrap_or("red"));
        let width = drawing.width.unwrap_or(2) as i32;

        // Create pen and brush
        let pen = CreatePen(0, width, color);
        let brush = CreateSolidBrush(color);
        let old_pen = SelectObject(hdc, HGDIOBJ(pen.0));
        let old_brush = SelectObject(hdc, HGDIOBJ(brush.0));

        match drawing.shape {
            DrawShape::Box | DrawShape::Highlight => {
                if drawing.nums.len() >= 4 {
                    let (x, y, w, h) = (drawing.nums[0] as i32, drawing.nums[1] as i32, drawing.nums[2] as i32, drawing.nums[3] as i32);
                    Rectangle(hdc, x, y, x + w, y + h);
                }
            }
            DrawShape::Circle => {
                if drawing.nums.len() >= 3 {
                    let (x, y, r) = (drawing.nums[0] as i32, drawing.nums[1] as i32, drawing.nums[2] as i32);
                    Ellipse(hdc, x - r, y - r, x + r, y + r);
                }
            }
            DrawShape::Ellipse => {
                if drawing.nums.len() >= 4 {
                    let (x, y, w, h) = (drawing.nums[0] as i32, drawing.nums[1] as i32, drawing.nums[2] as i32, drawing.nums[3] as i32);
                    Ellipse(hdc, x, y, x + w, y + h);
                }
            }
            DrawShape::Line | DrawShape::Arrow => {
                if drawing.nums.len() >= 4 {
                    let (x1, y1, x2, y2) = (
                        drawing.nums[0] as i32,
                        drawing.nums[1] as i32,
                        drawing.nums[2] as i32,
                        drawing.nums[3] as i32,
                    );
                    MoveToEx(hdc, x1, y1, None);
                    LineTo(hdc, x2, y2);
                }
            }
            DrawShape::Stroke => {
                if drawing.nums.len() >= 4 && drawing.nums.len() % 2 == 0 {
                    MoveToEx(hdc, drawing.nums[0] as i32, drawing.nums[1] as i32, None);
                    for i in (2..drawing.nums.len()).step_by(2) {
                        LineTo(hdc, drawing.nums[i] as i32, drawing.nums[i + 1] as i32);
                    }
                }
            }
            DrawShape::Pen | DrawShape::Marker => {
                if drawing.nums.len() >= 4 && drawing.nums.len() % 2 == 0 {
                    let mut cx = drawing.nums[0] as i32;
                    let mut cy = drawing.nums[1] as i32;
                    MoveToEx(hdc, cx, cy, None);
                    for i in (2..drawing.nums.len()).step_by(2) {
                        cx += drawing.nums[i] as i32;
                        cy += drawing.nums[i + 1] as i32;
                        LineTo(hdc, cx, cy);
                    }
                }
            }
            _ => {}
        }

        // Clean up GDI objects
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
        DeleteObject(HGDIOBJ(pen.0));
        DeleteObject(HGDIOBJ(brush.0));
    }

    /// Get the HWND for event handling.
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
}

impl Drop for DrawOverlay {
    fn drop(&mut self) {
        unsafe {
            windows::Win32::UI::WindowsAndMessaging::DestroyWindow(self.hwnd);
        }
    }
}

/// Parse a color name or hex value to RGB.
fn parse_color(color: &str) -> u32 {
    let color = color.to_lowercase();
    match color.as_str() {
        "red" => RGB(255, 0, 0),
        "orange" => RGB(255, 165, 0),
        "yellow" => RGB(255, 255, 0),
        "green" => RGB(0, 128, 0),
        "mint" => RGB(0, 255, 127),
        "teal" => RGB(0, 128, 128),
        "cyan" => RGB(0, 255, 255),
        "blue" => RGB(0, 0, 255),
        "indigo" => RGB(75, 0, 130),
        "purple" => RGB(128, 0, 128),
        "pink" => RGB(255, 192, 203),
        "brown" => RGB(165, 42, 42),
        "gray" | "grey" => RGB(128, 128, 128),
        "white" => RGB(255, 255, 255),
        "black" => RGB(0, 0, 0),
        _ => {
            // Try hex format #RRGGBB
            if color.starts_with('#') && color.len() >= 7 {
                if let Ok(r) = u8::from_str_radix(&color[1..3], 16) {
                    if let Ok(g) = u8::from_str_radix(&color[3..5], 16) {
                        if let Ok(b) = u8::from_str_radix(&color[5..7], 16) {
                            return RGB(r, g, b);
                        }
                    }
                }
            }
            RGB(255, 0, 0) // default to red
        }
    }
}
