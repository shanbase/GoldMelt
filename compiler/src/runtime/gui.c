/*
 * Gold GUI runtime: native windows, an immediate-mode canvas, and simple
 * child widgets (label, button, entry). The `gwindow` package exposes these
 * `__gold_gui_*` / `__gold_sleep_ms` entry points to Gold programs.
 *
 * Windows uses the Win32 API. Other platforms compile the same entry points
 * as stubs that report the GUI as unavailable, so programs still build and
 * run (dialogs keep their terminal fallback in platform.c).
 *
 * Drawing is double buffered: all __gold_gui_draw_* calls render into an
 * off-screen bitmap and __gold_gui_present copies it to the window. Widget
 * positions are client-area pixels; colors are 0xRRGGBB packed in i64.
 *
 * Event kinds returned by __gold_gui_poll (also exposed as gwindow.event_*):
 *   0 none, 1 quit, 2 key_down, 3 key_up, 4 mouse_down, 5 mouse_up,
 *   6 mouse_move, 7 resize, 8 command, 9 char, 10 wheel
 * The events array receives six i64 slots: x, y, key/code, button, modifiers
 * (1=shift, 2=ctrl, 4=alt), and widget handle for command events.
 */

#ifdef _WIN32
#ifndef _CRT_SECURE_NO_WARNINGS
#define _CRT_SECURE_NO_WARNINGS
#endif
#ifndef UNICODE
#define UNICODE
#endif
#ifndef _UNICODE
#define _UNICODE
#endif
#include <windows.h>
#include <windowsx.h>
#include <commdlg.h>
#endif

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void *__gold_str_alloc(int64_t size);

#define GOLD_GUI_NONE 0
#define GOLD_GUI_QUIT 1
#define GOLD_GUI_KEY_DOWN 2
#define GOLD_GUI_KEY_UP 3
#define GOLD_GUI_MOUSE_DOWN 4
#define GOLD_GUI_MOUSE_UP 5
#define GOLD_GUI_MOUSE_MOVE 6
#define GOLD_GUI_RESIZE 7
#define GOLD_GUI_COMMAND 8
#define GOLD_GUI_CHAR 9
#define GOLD_GUI_WHEEL 10

/* Modifier bits stored in event slot 4. */
#define GOLD_MOD_SHIFT 1
#define GOLD_MOD_CONTROL 2
#define GOLD_MOD_ALT 4

#ifdef _WIN32

#define GOLD_MAX_WINDOWS 16
#define GOLD_EVENT_CAP 256
#define GOLD_MAX_FONTS 32

typedef struct {
    int kind;
    int x;
    int y;
    int key;
    int button;
    int mods;
    int64_t widget;
} GoldEvent;

typedef struct {
    HWND hwnd;
    HDC buffer_dc;
    HBITMAP buffer_bitmap;
    HGDIOBJ buffer_old;
    int width;
    int height;
    HFONT control_font;
    HFONT fonts[GOLD_MAX_FONTS];
    int font_px[GOLD_MAX_FONTS];
    int font_count;
    GoldEvent events[GOLD_EVENT_CAP];
    int head;
    int count;
    int open;
    int warned;
} GoldWindow;

static GoldWindow *gold_windows[GOLD_MAX_WINDOWS];
static int gold_class_ready = 0;

static GoldWindow *gold_find(int64_t handle) {
    GoldWindow *gs = (GoldWindow *)(intptr_t)handle;
    for (int i = 0; i < GOLD_MAX_WINDOWS; i++) {
        if (gold_windows[i] == gs) {
            return gs;
        }
    }
    return NULL;
}

static int gold_modifiers(void) {
    int mods = 0;
    if (GetKeyState(VK_SHIFT) & 0x8000) mods |= GOLD_MOD_SHIFT;
    if (GetKeyState(VK_CONTROL) & 0x8000) mods |= GOLD_MOD_CONTROL;
    if (GetKeyState(VK_MENU) & 0x8000) mods |= GOLD_MOD_ALT;
    return mods;
}

static void gold_push(GoldWindow *gs, int kind, int x, int y, int key, int button,
                      int64_t widget) {
    if (gs->count >= GOLD_EVENT_CAP) {
        return;
    }
    GoldEvent *event = &gs->events[(gs->head + gs->count) % GOLD_EVENT_CAP];
    event->kind = kind;
    event->x = x;
    event->y = y;
    event->key = key;
    event->button = button;
    event->mods = gold_modifiers();
    event->widget = widget;
    gs->count++;
}

static WCHAR *gold_utf8_to_wide(const char *utf8) {
    int length = MultiByteToWideChar(CP_UTF8, 0, utf8, -1, NULL, 0);
    WCHAR *wide = (WCHAR *)malloc((size_t)length * sizeof(WCHAR));
    if (!wide) {
        return NULL;
    }
    MultiByteToWideChar(CP_UTF8, 0, utf8, -1, wide, length);
    return wide;
}

/* Returns a managed Gold string; caller owns the drop like any str value. */
static char *gold_wide_to_utf8(const WCHAR *wide, int wide_length) {
    int length = WideCharToMultiByte(CP_UTF8, 0, wide, wide_length, NULL, 0, NULL, NULL);
    char *text = (char *)__gold_str_alloc((int64_t)length + 1);
    WideCharToMultiByte(CP_UTF8, 0, wide, wide_length, text, length, NULL, NULL);
    text[length] = '\0';
    return text;
}

static COLORREF gold_color(int64_t packed) {
    uint64_t value = (uint64_t)packed;
    return RGB((unsigned char)((value >> 16) & 0xFF),
               (unsigned char)((value >> 8) & 0xFF),
               (unsigned char)(value & 0xFF));
}

static HFONT gold_font(GoldWindow *gs, int pixels) {
    if (pixels < 8) {
        pixels = 8;
    }
    if (pixels > 96) {
        pixels = 96;
    }
    for (int i = 0; i < gs->font_count; i++) {
        if (gs->font_px[i] == pixels) {
            return gs->fonts[i];
        }
    }
    if (gs->font_count >= GOLD_MAX_FONTS) {
        return gs->fonts[0];
    }
    HFONT font = CreateFontW(-pixels, 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE,
                             DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
                             CLEARTYPE_QUALITY, DEFAULT_PITCH | FF_DONTCARE, L"Segoe UI");
    if (!font) {
        font = (HFONT)GetStockObject(DEFAULT_GUI_FONT);
    }
    gs->fonts[gs->font_count] = font;
    gs->font_px[gs->font_count] = pixels;
    gs->font_count++;
    return font;
}

static void gold_recreate_buffer(GoldWindow *gs) {
    if (!gs->buffer_dc || gs->width <= 0 || gs->height <= 0) {
        return;
    }
    if (gs->buffer_bitmap) {
        SelectObject(gs->buffer_dc, gs->buffer_old);
        DeleteObject(gs->buffer_bitmap);
        gs->buffer_bitmap = NULL;
    }
    HDC screen_dc = GetDC(NULL);
    gs->buffer_bitmap = CreateCompatibleBitmap(screen_dc, gs->width, gs->height);
    ReleaseDC(NULL, screen_dc);
    if (!gs->buffer_bitmap) {
        return;
    }
    gs->buffer_old = SelectObject(gs->buffer_dc, gs->buffer_bitmap);
    RECT area = {0, 0, gs->width, gs->height};
    HBRUSH black = CreateSolidBrush(RGB(0, 0, 0));
    FillRect(gs->buffer_dc, &area, black);
    DeleteObject(black);
}

static void gold_delete_font(HFONT font) {
    if (font && font != GetStockObject(DEFAULT_GUI_FONT)) {
        DeleteObject(font);
    }
}

static void gold_free_resources(GoldWindow *gs) {
    if (gs->buffer_dc) {
        if (gs->buffer_bitmap) {
            SelectObject(gs->buffer_dc, gs->buffer_old);
            DeleteObject(gs->buffer_bitmap);
            gs->buffer_bitmap = NULL;
        }
        DeleteDC(gs->buffer_dc);
        gs->buffer_dc = NULL;
    }
    for (int i = 0; i < gs->font_count; i++) {
        gold_delete_font(gs->fonts[i]);
    }
    gs->font_count = 0;
    gs->control_font = NULL;
}

static LRESULT CALLBACK gold_wndproc(HWND hwnd, UINT message, WPARAM wparam, LPARAM lparam) {
    GoldWindow *gs = (GoldWindow *)GetWindowLongPtrW(hwnd, GWLP_USERDATA);
    switch (message) {
    case WM_NCCREATE: {
        CREATESTRUCTW *create = (CREATESTRUCTW *)lparam;
        gs = (GoldWindow *)create->lpCreateParams;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (LONG_PTR)gs);
        gs->hwnd = hwnd;
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }
    case WM_SIZE:
        if (gs) {
            gs->width = LOWORD(lparam);
            gs->height = HIWORD(lparam);
            gold_recreate_buffer(gs);
            gold_push(gs, GOLD_GUI_RESIZE, gs->width, gs->height, 0, 0, 0);
        }
        return 0;
    case WM_PAINT: {
        PAINTSTRUCT paint;
        HDC hdc = BeginPaint(hwnd, &paint);
        if (gs && gs->buffer_dc && gs->buffer_bitmap) {
            BitBlt(hdc, paint.rcPaint.left, paint.rcPaint.top,
                   paint.rcPaint.right - paint.rcPaint.left,
                   paint.rcPaint.bottom - paint.rcPaint.top,
                   gs->buffer_dc, paint.rcPaint.left, paint.rcPaint.top, SRCCOPY);
        }
        EndPaint(hwnd, &paint);
        return 0;
    }
    case WM_ERASEBKGND:
        return 1;
    case WM_KEYDOWN:
        if (gs) {
            gold_push(gs, GOLD_GUI_KEY_DOWN, 0, 0, (int)wparam, 0, 0);
        }
        return 0;
    case WM_KEYUP:
        if (gs) {
            gold_push(gs, GOLD_GUI_KEY_UP, 0, 0, (int)wparam, 0, 0);
        }
        return 0;
    case WM_CHAR:
        if (gs && wparam >= 32 && wparam != 127) {
            gold_push(gs, GOLD_GUI_CHAR, 0, 0, (int)wparam, 0, 0);
        }
        return 0;
    case WM_LBUTTONDOWN:
        if (gs) {
            gold_push(gs, GOLD_GUI_MOUSE_DOWN, GET_X_LPARAM(lparam), GET_Y_LPARAM(lparam),
                      0, 0, 0);
        }
        return 0;
    case WM_LBUTTONUP:
        if (gs) {
            gold_push(gs, GOLD_GUI_MOUSE_UP, GET_X_LPARAM(lparam), GET_Y_LPARAM(lparam),
                      0, 0, 0);
        }
        return 0;
    case WM_RBUTTONDOWN:
        if (gs) {
            gold_push(gs, GOLD_GUI_MOUSE_DOWN, GET_X_LPARAM(lparam), GET_Y_LPARAM(lparam),
                      0, 1, 0);
        }
        return 0;
    case WM_RBUTTONUP:
        if (gs) {
            gold_push(gs, GOLD_GUI_MOUSE_UP, GET_X_LPARAM(lparam), GET_Y_LPARAM(lparam),
                      0, 1, 0);
        }
        return 0;
    case WM_MBUTTONDOWN:
        if (gs) {
            gold_push(gs, GOLD_GUI_MOUSE_DOWN, GET_X_LPARAM(lparam), GET_Y_LPARAM(lparam),
                      0, 2, 0);
        }
        return 0;
    case WM_MBUTTONUP:
        if (gs) {
            gold_push(gs, GOLD_GUI_MOUSE_UP, GET_X_LPARAM(lparam), GET_Y_LPARAM(lparam),
                      0, 2, 0);
        }
        return 0;
    case WM_MOUSEMOVE:
        if (gs) {
            gold_push(gs, GOLD_GUI_MOUSE_MOVE, GET_X_LPARAM(lparam), GET_Y_LPARAM(lparam),
                      0, 0, 0);
        }
        return 0;
    case WM_MOUSEWHEEL:
        if (gs) {
            gold_push(gs, GOLD_GUI_WHEEL, 0, 0, (int)GET_WHEEL_DELTA_WPARAM(wparam), 0, 0);
        }
        return 0;
    case WM_COMMAND:
        if (gs) {
            int notify = HIWORD(wparam);
            if (notify == BN_CLICKED || notify == EN_CHANGE || notify == EN_SETFOCUS ||
                notify == EN_KILLFOCUS) {
                gold_push(gs, GOLD_GUI_COMMAND, 0, 0, notify, 0,
                          (int64_t)(intptr_t)(HWND)lparam);
            }
        }
        return 0;
    case WM_DESTROY:
        if (gs) {
            gs->open = 0;
            gs->hwnd = NULL;
            gold_free_resources(gs);
            gold_push(gs, GOLD_GUI_QUIT, 0, 0, 0, 0, 0);
        }
        return 0;
    default:
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }
}

static int gold_register_class(void) {
    if (gold_class_ready) {
        return 1;
    }
    WNDCLASSEXW wc;
    memset(&wc, 0, sizeof(wc));
    wc.cbSize = sizeof(wc);
    wc.style = CS_HREDRAW | CS_VREDRAW;
    wc.lpfnWndProc = gold_wndproc;
    wc.hInstance = GetModuleHandleW(NULL);
    wc.hCursor = LoadCursorW(NULL, IDC_ARROW);
    wc.hbrBackground = (HBRUSH)GetStockObject(BLACK_BRUSH);
    wc.lpszClassName = L"GoldWindow";
    if (!RegisterClassExW(&wc)) {
        return 0;
    }
    gold_class_ready = 1;
    return 1;
}

static void gold_init_buffer(GoldWindow *gs) {
    RECT client;
    GetClientRect(gs->hwnd, &client);
    gs->width = client.right - client.left;
    gs->height = client.bottom - client.top;
    gs->buffer_dc = CreateCompatibleDC(NULL);
    gold_recreate_buffer(gs);
    gs->control_font = gold_font(gs, 16);
}

static HWND gold_control(GoldWindow *gs, const WCHAR *class_name, const WCHAR *text,
                         DWORD style, int x, int y, int w, int h) {
    HWND control = CreateWindowExW(0, class_name, text,
                                   WS_CHILD | WS_VISIBLE | WS_TABSTOP | style, x, y, w, h,
                                   gs->hwnd, NULL,
                                   (HINSTANCE)GetWindowLongPtrW(gs->hwnd, GWLP_HINSTANCE),
                                   NULL);
    if (control && gs->control_font) {
        SendMessageW(control, WM_SETFONT, (WPARAM)gs->control_font, TRUE);
    }
    return control;
}

int64_t __gold_gui_open(const char *title, int64_t width, int64_t height) {
    if (width < 64) {
        width = 64;
    }
    if (height < 64) {
        height = 64;
    }
    if (!gold_register_class()) {
        return 0;
    }
    int slot = -1;
    for (int i = 0; i < GOLD_MAX_WINDOWS; i++) {
        if (gold_windows[i] == NULL) {
            slot = i;
            break;
        }
    }
    if (slot < 0) {
        return 0;
    }
    GoldWindow *gs = (GoldWindow *)calloc(1, sizeof(GoldWindow));
    if (!gs) {
        return 0;
    }
    gold_windows[slot] = gs;

    WCHAR *wide_title = gold_utf8_to_wide(title ? title : "Gold");

    /* AdjustWindowRect makes the requested size the client area, so canvas
     * coordinates map 1:1 to window pixels. */
    RECT rect = {0, 0, (LONG)width, (LONG)height};
    AdjustWindowRect(&rect, WS_OVERLAPPEDWINDOW, FALSE);
    int frame_w = (rect.right - rect.left) - (int)width;
    int frame_h = (rect.bottom - rect.top) - (int)height;

    HWND hwnd = CreateWindowExW(0, L"GoldWindow", wide_title ? wide_title : L"Gold",
                                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                                CW_USEDEFAULT, CW_USEDEFAULT,
                                (int)width + frame_w, (int)height + frame_h,
                                NULL, NULL, GetModuleHandleW(NULL), gs);
    free(wide_title);
    if (!hwnd) {
        gold_windows[slot] = NULL;
        free(gs);
        return 0;
    }
    gs->open = 1;
    gold_init_buffer(gs);
    {
        HDC window_dc = GetDC(hwnd);
        if (window_dc && gs->buffer_dc && gs->buffer_bitmap) {
            BitBlt(window_dc, 0, 0, gs->width, gs->height, gs->buffer_dc, 0, 0, SRCCOPY);
        }
        if (window_dc) {
            ReleaseDC(hwnd, window_dc);
        }
    }
    return (int64_t)(intptr_t)gs;
}

void __gold_gui_close(int64_t handle) {
    GoldWindow *gs = gold_find(handle);
    if (gs && gs->hwnd) {
        DestroyWindow(gs->hwnd);
    }
}

int64_t __gold_gui_is_open(int64_t handle) {
    GoldWindow *gs = gold_find(handle);
    return gs && gs->open ? 1 : 0;
}

void __gold_gui_set_title(int64_t handle, const char *title) {
    GoldWindow *gs = gold_find(handle);
    if (!gs || !gs->hwnd || !title) {
        return;
    }
    WCHAR *wide = gold_utf8_to_wide(title);
    if (wide) {
        SetWindowTextW(gs->hwnd, wide);
        free(wide);
    }
}

int64_t __gold_gui_set_window_title(int64_t handle, const char *title) {
    if (!handle || !title) {
        return 0;
    }
    WCHAR *wide = gold_utf8_to_wide(title);
    if (!wide) {
        return 0;
    }
    BOOL ok = SetWindowTextW((HWND)(intptr_t)handle, wide);
    free(wide);
    return ok ? 1 : 0;
}

int64_t __gold_gui_set_clipboard_text(const char *text) {
    if (!text) {
        return 0;
    }
    WCHAR *wide = gold_utf8_to_wide(text);
    if (!wide) {
        return 0;
    }
    int64_t ok = 0;
    if (OpenClipboard(NULL)) {
        EmptyClipboard();
        size_t bytes = (wcslen(wide) + 1) * sizeof(WCHAR);
        HGLOBAL memory = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if (memory) {
            void *destination = GlobalLock(memory);
            if (destination) {
                memcpy(destination, wide, bytes);
                GlobalUnlock(memory);
                if (SetClipboardData(CF_UNICODETEXT, memory)) {
                    ok = 1;
                } else {
                    GlobalFree(memory);
                }
            } else {
                GlobalFree(memory);
            }
        }
        CloseClipboard();
    }
    free(wide);
    return ok;
}

char *__gold_gui_get_clipboard_text(void) {
    if (!OpenClipboard(NULL)) {
        char *empty = (char *)__gold_str_alloc(1);
        empty[0] = '\0';
        return empty;
    }
    HANDLE data = GetClipboardData(CF_UNICODETEXT);
    if (!data) {
        CloseClipboard();
        char *empty = (char *)__gold_str_alloc(1);
        empty[0] = '\0';
        return empty;
    }
    const WCHAR *wide = (const WCHAR *)GlobalLock(data);
    if (!wide) {
        CloseClipboard();
        char *empty = (char *)__gold_str_alloc(1);
        empty[0] = '\0';
        return empty;
    }
    char *text = gold_wide_to_utf8(wide, (int)wcslen(wide));
    GlobalUnlock(data);
    CloseClipboard();
    return text;
}

int64_t __gold_gui_poll(int64_t handle, void *events) {
    GoldWindow *gs = gold_find(handle);
    if (!gs) {
        return GOLD_GUI_NONE;
    }
    MSG message;
    while (PeekMessageW(&message, NULL, 0, 0, PM_REMOVE)) {
        if (message.message == WM_QUIT) {
            continue;
        }
        TranslateMessage(&message);
        DispatchMessageW(&message);
    }
    if (gs->count == 0) {
        /* A closed window with a drained queue releases its bookkeeping. */
        if (!gs->open) {
            for (int i = 0; i < GOLD_MAX_WINDOWS; i++) {
                if (gold_windows[i] == gs) {
                    gold_windows[i] = NULL;
                    break;
                }
            }
            free(gs);
        }
        return GOLD_GUI_NONE;
    }
    GoldEvent event = gs->events[gs->head];
    gs->head = (gs->head + 1) % GOLD_EVENT_CAP;
    gs->count--;

    int64_t *slots = *(int64_t **)((char *)events + 8);
    slots[0] = event.x;
    slots[1] = event.y;
    slots[2] = event.key;
    slots[3] = event.button;
    slots[4] = event.mods;
    slots[5] = event.widget;
    return event.kind;
}

int64_t __gold_gui_key_state(int64_t handle, int64_t virtual_key) {
    (void)handle;
    return (GetAsyncKeyState((int)virtual_key) & 0x8000) ? 1 : 0;
}

int64_t __gold_gui_modifiers(int64_t handle) {
    (void)handle;
    return gold_modifiers();
}

static GoldWindow *gold_canvas(int64_t handle) {
    GoldWindow *gs = gold_find(handle);
    if (!gs || !gs->open || !gs->buffer_dc || !gs->buffer_bitmap) {
        return NULL;
    }
    return gs;
}

void __gold_gui_clear(int64_t handle, int64_t color) {
    GoldWindow *gs = gold_canvas(handle);
    if (!gs) {
        return;
    }
    HBRUSH brush = CreateSolidBrush(gold_color(color));
    RECT area = {0, 0, gs->width, gs->height};
    FillRect(gs->buffer_dc, &area, brush);
    DeleteObject(brush);
}

void __gold_gui_fill_rect(int64_t handle, int64_t x, int64_t y, int64_t w, int64_t h,
                          int64_t color) {
    GoldWindow *gs = gold_canvas(handle);
    if (!gs || w <= 0 || h <= 0) {
        return;
    }
    HBRUSH brush = CreateSolidBrush(gold_color(color));
    RECT area = {(LONG)x, (LONG)y, (LONG)(x + w), (LONG)(y + h)};
    FillRect(gs->buffer_dc, &area, brush);
    DeleteObject(brush);
}

void __gold_gui_draw_rect(int64_t handle, int64_t x, int64_t y, int64_t w, int64_t h,
                          int64_t color, int64_t thickness) {
    if (thickness < 1) {
        thickness = 1;
    }
    __gold_gui_fill_rect(handle, x, y, w, thickness, color);
    __gold_gui_fill_rect(handle, x, y + h - thickness, w, thickness, color);
    __gold_gui_fill_rect(handle, x, y + thickness, thickness, h - 2 * thickness, color);
    __gold_gui_fill_rect(handle, x + w - thickness, y + thickness, thickness,
                         h - 2 * thickness, color);
}

void __gold_gui_draw_line(int64_t handle, int64_t x0, int64_t y0, int64_t x1, int64_t y1,
                          int64_t color, int64_t thickness) {
    GoldWindow *gs = gold_canvas(handle);
    if (!gs) {
        return;
    }
    if (thickness < 1) {
        thickness = 1;
    }
    HPEN pen = CreatePen(PS_SOLID, (int)thickness, gold_color(color));
    if (!pen) {
        return;
    }
    HPEN old = (HPEN)SelectObject(gs->buffer_dc, pen);
    MoveToEx(gs->buffer_dc, (int)x0, (int)y0, NULL);
    LineTo(gs->buffer_dc, (int)x1, (int)y1);
    SelectObject(gs->buffer_dc, old);
    DeleteObject(pen);
}

void __gold_gui_draw_circle(int64_t handle, int64_t cx, int64_t cy, int64_t radius,
                            int64_t color, int64_t filled) {
    GoldWindow *gs = gold_canvas(handle);
    if (!gs || radius <= 0) {
        return;
    }
    HBRUSH brush;
    HPEN pen;
    COLORREF rgb = gold_color(color);
    if (filled) {
        brush = CreateSolidBrush(rgb);
        pen = (HPEN)GetStockObject(NULL_BRUSH);
    } else {
        brush = (HBRUSH)GetStockObject(HOLLOW_BRUSH);
        pen = CreatePen(PS_SOLID, 1, rgb);
    }
    HBRUSH old_brush = (HBRUSH)SelectObject(gs->buffer_dc, brush);
    HPEN old_pen = (HPEN)SelectObject(gs->buffer_dc, pen);
    Ellipse(gs->buffer_dc, (int)(cx - radius), (int)(cy - radius),
            (int)(cx + radius), (int)(cy + radius));
    SelectObject(gs->buffer_dc, old_pen);
    SelectObject(gs->buffer_dc, old_brush);
    if (filled) {
        DeleteObject(brush);
    } else {
        DeleteObject(pen);
    }
}

void __gold_gui_draw_text(int64_t handle, int64_t x, int64_t y, const char *text,
                          int64_t color, int64_t size) {
    GoldWindow *gs = gold_canvas(handle);
    if (!gs || !text) {
        return;
    }
    if (size < 8) {
        size = 8;
    }
    WCHAR *wide = gold_utf8_to_wide(text);
    if (!wide) {
        return;
    }
    HFONT font = gold_font(gs, (int)size);
    HFONT old_font = (HFONT)SelectObject(gs->buffer_dc, font);
    SetBkMode(gs->buffer_dc, TRANSPARENT);
    SetTextColor(gs->buffer_dc, gold_color(color));
    ExtTextOutW(gs->buffer_dc, (int)x, (int)y, 0, NULL, wide, (UINT)lstrlenW(wide), NULL);
    SelectObject(gs->buffer_dc, old_font);
    free(wide);
}

void __gold_gui_present(int64_t handle) {
    GoldWindow *gs = gold_find(handle);
    if (!gs || !gs->open || !gs->hwnd || !gs->buffer_dc || !gs->buffer_bitmap) {
        return;
    }
    HDC window_dc = GetDC(gs->hwnd);
    if (window_dc) {
        BitBlt(window_dc, 0, 0, gs->width, gs->height, gs->buffer_dc, 0, 0, SRCCOPY);
        ReleaseDC(gs->hwnd, window_dc);
        InvalidateRect(gs->hwnd, NULL, FALSE);
    }
}

static int64_t gold_widget(GoldWindow *gs, const WCHAR *class_name, const char *text,
                           DWORD style, int64_t x, int64_t y, int64_t w, int64_t h) {
    if (!gs || !gs->open || !gs->hwnd || w <= 0 || h <= 0) {
        return 0;
    }
    WCHAR *wide = text ? gold_utf8_to_wide(text) : NULL;
    HWND control = gold_control(gs, class_name, wide ? wide : L"", style,
                                (int)x, (int)y, (int)w, (int)h);
    free(wide);
    return (int64_t)(intptr_t)control;
}

int64_t __gold_gui_label(int64_t handle, const char *text, int64_t x, int64_t y,
                         int64_t w, int64_t h) {
    GoldWindow *gs = gold_find(handle);
    return gold_widget(gs, L"STATIC", text, SS_LEFT, x, y, w, h);
}

int64_t __gold_gui_button(int64_t handle, const char *text, int64_t x, int64_t y,
                          int64_t w, int64_t h) {
    GoldWindow *gs = gold_find(handle);
    return gold_widget(gs, L"BUTTON", text, BS_PUSHBUTTON, x, y, w, h);
}

int64_t __gold_gui_entry(int64_t handle, int64_t x, int64_t y, int64_t w, int64_t h) {
    GoldWindow *gs = gold_find(handle);
    return gold_widget(gs, L"EDIT", NULL, ES_AUTOHSCROLL | WS_BORDER, x, y, w, h);
}

void __gold_gui_widget_move(int64_t widget, int64_t x, int64_t y, int64_t w, int64_t h) {
    HWND control = (HWND)(intptr_t)widget;
    if (control) {
        SetWindowPos(control, NULL, (int)x, (int)y, (int)w, (int)h,
                     SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

void __gold_gui_widget_set_text(int64_t widget, const char *text) {
    HWND control = (HWND)(intptr_t)widget;
    if (!control || !text) {
        return;
    }
    WCHAR *wide = gold_utf8_to_wide(text);
    if (wide) {
        SetWindowTextW(control, wide);
        free(wide);
    }
}

char *__gold_gui_widget_get_text(int64_t widget) {
    HWND control = (HWND)(intptr_t)widget;
    if (!control) {
        char *empty = (char *)__gold_str_alloc(1);
        empty[0] = '\0';
        return empty;
    }
    int length = GetWindowTextLengthW(control);
    WCHAR *wide = (WCHAR *)malloc((size_t)(length + 1) * sizeof(WCHAR));
    if (!wide) {
        char *empty = (char *)__gold_str_alloc(1);
        empty[0] = '\0';
        return empty;
    }
    GetWindowTextW(control, wide, length + 1);
    char *text = gold_wide_to_utf8(wide, length);
    free(wide);
    return text;
}

void __gold_gui_widget_set_enabled(int64_t widget, int64_t enabled) {
    HWND control = (HWND)(intptr_t)widget;
    if (control) {
        EnableWindow(control, enabled ? TRUE : FALSE);
    }
}

void __gold_gui_widget_set_focus(int64_t widget) {
    HWND control = (HWND)(intptr_t)widget;
    if (control) {
        SetFocus(control);
    }
}

int64_t __gold_gui_frame(int64_t handle, int64_t x, int64_t y, int64_t w, int64_t h) {
    GoldWindow *gs = gold_find(handle);
    return gold_widget(gs, L"STATIC", "", SS_ETCHEDFRAME, x, y, w, h);
}

/* Writes [x, y, width, height] of the widget relative to its parent's
 * client area into out[0..4]. */
void __gold_gui_widget_rect(int64_t widget, int64_t *out) {
    HWND control = (HWND)(intptr_t)widget;
    for (int i = 0; i < 4; i++) {
        out[i] = 0;
    }
    if (!control) {
        return;
    }
    RECT rect;
    if (!GetWindowRect(control, &rect)) {
        return;
    }
    HWND parent = GetParent(control);
    POINT points[2] = {{rect.left, rect.top}, {rect.right, rect.bottom}};
    MapWindowPoints(HWND_DESKTOP, parent ? parent : HWND_DESKTOP, points, 2);
    out[0] = points[0].x;
    out[1] = points[0].y;
    out[2] = points[1].x - points[0].x;
    out[3] = points[1].y - points[0].y;
}

/* Writes the window's client [width, height] into out[0..2]. */
void __gold_gui_client_size(int64_t handle, int64_t *out) {
    GoldWindow *gs = gold_find(handle);
    out[0] = 0;
    out[1] = 0;
    if (!gs || !gs->hwnd) {
        return;
    }
    RECT rect;
    if (GetClientRect(gs->hwnd, &rect)) {
        out[0] = rect.right - rect.left;
        out[1] = rect.bottom - rect.top;
    }
}

void __gold_sleep_ms(int64_t milliseconds) {
    if (milliseconds < 0) {
        milliseconds = 0;
    }
    if (milliseconds > 0) {
        Sleep((DWORD)milliseconds);
    } else {
        Sleep(0);
    }
}

/*
 * Native dialog entry points used by Rust packages. Gold code reaches the
 * same behavior through codegen's inline lowering of __gold_window_show /
 * __gold_window_ask_yes_no; these symbols exist so native libraries can
 * call them too.
 */
void __gold_window_show(const char *title, const char *message, int64_t flags) {
    MessageBoxA(NULL, message ? message : "", title ? title : "", (UINT)flags);
}

int64_t __gold_window_ask_yes_no(const char *title, const char *message) {
    int answer = MessageBoxA(NULL, message ? message : "", title ? title : "",
                             MB_YESNO | MB_ICONQUESTION);
    return answer == IDYES ? 1 : 0;
}

static char *gold_file_dialog(const char *title, const char *initial, int save) {
    WCHAR filebuf[32768];
    WCHAR *wide_title = gold_utf8_to_wide(title ? title : "");
    WCHAR *wide_initial = gold_utf8_to_wide(initial ? initial : "");
    int64_t copy_i = 0;
    filebuf[0] = L'\0';
    if (wide_initial) {
        while (wide_initial[copy_i] && copy_i < 32767) {
            filebuf[copy_i] = wide_initial[copy_i];
            copy_i = copy_i + 1;
        }
        filebuf[copy_i] = L'\0';
    }
    OPENFILENAMEW dialog;
    memset(&dialog, 0, sizeof(dialog));
    dialog.lStructSize = sizeof(dialog);
    dialog.lpstrFile = filebuf;
    dialog.nMaxFile = 32768;
    dialog.lpstrFilter = L"Text Files (*.txt)\0*.txt\0All Files (*.*)\0*.*\0";
    dialog.lpstrTitle = wide_title;
    dialog.Flags = OFN_EXPLORER | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
    if (save) {
        dialog.Flags = dialog.Flags | OFN_OVERWRITEPROMPT;
    } else {
        dialog.Flags = dialog.Flags | OFN_FILEMUSTEXIST;
    }
    BOOL accepted = save ? GetSaveFileNameW(&dialog) : GetOpenFileNameW(&dialog);
    char *result;
    if (accepted) {
        result = gold_wide_to_utf8(filebuf, (int)lstrlenW(filebuf));
    } else {
        result = (char *)__gold_str_alloc(1);
        result[0] = '\0';
    }
    free(wide_title);
    free(wide_initial);
    return result;
}

char *__gold_gui_open_dialog(const char *title, const char *initial) {
    return gold_file_dialog(title, initial, 0);
}

char *__gold_gui_save_dialog(const char *title, const char *initial) {
    return gold_file_dialog(title, initial, 1);
}

#else /* !_WIN32: portable stubs */

#include <sys/time.h>

static int gold_gui_warned = 0;

static void gold_gui_unavailable(void) {
    if (!gold_gui_warned) {
        gold_gui_warned = 1;
        fprintf(stderr, "gwindow: native windows are only available on Windows; "
                        "GUI calls will have no effect\n");
    }
}

int64_t __gold_gui_open(const char *title, int64_t width, int64_t height) {
    (void)title;
    (void)width;
    (void)height;
    gold_gui_unavailable();
    return 0;
}

void __gold_gui_close(int64_t handle) {
    (void)handle;
}

int64_t __gold_gui_is_open(int64_t handle) {
    (void)handle;
    return 0;
}

void __gold_gui_set_title(int64_t handle, const char *title) {
    (void)handle;
    (void)title;
}

int64_t __gold_gui_set_window_title(int64_t handle, const char *title) {
    (void)handle;
    (void)title;
    return 0;
}

int64_t __gold_gui_set_clipboard_text(const char *text) {
    (void)text;
    return 0;
}

char *__gold_gui_get_clipboard_text(void) {
    char *empty = (char *)__gold_str_alloc(1);
    empty[0] = '\0';
    return empty;
}

int64_t __gold_gui_poll(int64_t handle, void *events) {
    (void)handle;
    (void)events;
    return GOLD_GUI_QUIT;
}

int64_t __gold_gui_key_state(int64_t handle, int64_t virtual_key) {
    (void)handle;
    (void)virtual_key;
    return 0;
}

int64_t __gold_gui_modifiers(int64_t handle) {
    (void)handle;
    return 0;
}

void __gold_gui_clear(int64_t handle, int64_t color) {
    (void)handle;
    (void)color;
}

void __gold_gui_fill_rect(int64_t handle, int64_t x, int64_t y, int64_t w, int64_t h,
                          int64_t color) {
    (void)handle;
    (void)x;
    (void)y;
    (void)w;
    (void)h;
    (void)color;
}

void __gold_gui_draw_rect(int64_t handle, int64_t x, int64_t y, int64_t w, int64_t h,
                          int64_t color, int64_t thickness) {
    (void)handle;
    (void)x;
    (void)y;
    (void)w;
    (void)h;
    (void)color;
    (void)thickness;
}

void __gold_gui_draw_line(int64_t handle, int64_t x0, int64_t y0, int64_t x1, int64_t y1,
                          int64_t color, int64_t thickness) {
    (void)handle;
    (void)x0;
    (void)y0;
    (void)x1;
    (void)y1;
    (void)color;
    (void)thickness;
}

void __gold_gui_draw_circle(int64_t handle, int64_t cx, int64_t cy, int64_t radius,
                            int64_t color, int64_t filled) {
    (void)handle;
    (void)cx;
    (void)cy;
    (void)radius;
    (void)color;
    (void)filled;
}

void __gold_gui_draw_text(int64_t handle, int64_t x, int64_t y, const char *text,
                          int64_t color, int64_t size) {
    (void)handle;
    (void)x;
    (void)y;
    (void)text;
    (void)color;
    (void)size;
}

void __gold_gui_present(int64_t handle) {
    (void)handle;
}

int64_t __gold_gui_label(int64_t handle, const char *text, int64_t x, int64_t y,
                         int64_t w, int64_t h) {
    (void)handle;
    (void)text;
    (void)x;
    (void)y;
    (void)w;
    (void)h;
    return 0;
}

int64_t __gold_gui_button(int64_t handle, const char *text, int64_t x, int64_t y,
                          int64_t w, int64_t h) {
    (void)handle;
    (void)text;
    (void)x;
    (void)y;
    (void)w;
    (void)h;
    return 0;
}

int64_t __gold_gui_entry(int64_t handle, int64_t x, int64_t y, int64_t w, int64_t h) {
    (void)handle;
    (void)x;
    (void)y;
    (void)w;
    (void)h;
    return 0;
}

void __gold_gui_widget_move(int64_t widget, int64_t x, int64_t y, int64_t w, int64_t h) {
    (void)widget;
    (void)x;
    (void)y;
    (void)w;
    (void)h;
}

void __gold_gui_widget_set_text(int64_t widget, const char *text) {
    (void)widget;
    (void)text;
}

char *__gold_gui_widget_get_text(int64_t widget) {
    (void)widget;
    char *empty = (char *)__gold_str_alloc(1);
    empty[0] = '\0';
    return empty;
}

void __gold_gui_widget_set_enabled(int64_t widget, int64_t enabled) {
    (void)widget;
    (void)enabled;
}

void __gold_gui_widget_set_focus(int64_t widget) {
    (void)widget;
}

int64_t __gold_gui_frame(int64_t handle, int64_t x, int64_t y, int64_t w, int64_t h) {
    (void)handle;
    (void)x;
    (void)y;
    (void)w;
    (void)h;
    return 0;
}

void __gold_gui_widget_rect(int64_t widget, int64_t *out) {
    (void)widget;
    for (int i = 0; i < 4; i++) {
        out[i] = 0;
    }
}

void __gold_gui_client_size(int64_t handle, int64_t *out) {
    (void)handle;
    out[0] = 0;
    out[1] = 0;
}

void __gold_sleep_ms(int64_t milliseconds) {
    (void)milliseconds;
    struct timeval tv;
    tv.tv_sec = milliseconds / 1000;
    tv.tv_usec = (milliseconds % 1000) * 1000L;
    select(0, NULL, NULL, NULL, &tv);
}

void __gold_window_show(const char *title, const char *message, int64_t flags) {
    (void)flags;
    fprintf(stdout, "%s: %s\n", title ? title : "", message ? message : "");
    fflush(stdout);
}

int64_t __gold_window_ask_yes_no(const char *title, const char *message) {
    fprintf(stdout, "%s: %s [y/N] ", title ? title : "", message ? message : "");
    fflush(stdout);
    int ch = getchar();
    int yes = ch == 'y' || ch == 'Y';
    while (ch != '\n' && ch != EOF) {
        ch = getchar();
    }
    return yes ? 1 : 0;
}

char *__gold_gui_open_dialog(const char *title, const char *initial) {
    (void)title;
    (void)initial;
    char *empty = (char *)__gold_str_alloc(1);
    empty[0] = '\0';
    return empty;
}

char *__gold_gui_save_dialog(const char *title, const char *initial) {
    (void)title;
    (void)initial;
    char *empty = (char *)__gold_str_alloc(1);
    empty[0] = '\0';
    return empty;
}

#endif /* _WIN32 */
