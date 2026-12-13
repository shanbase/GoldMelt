//! Table-driven description of the `__gold_*` runtime intrinsics that back
//! file, time, randomness, and GUI builtins. Semantic analysis and LLVM
//! lowering share this table so signatures stay in sync.

use crate::ast::Type;

/// Gold-level parameter type of an intrinsic argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Param {
    Str,
    I64,
    F64,
    I64Array,
}

/// Gold-level return type of an intrinsic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ret {
    Unit,
    I64,
    F64,
    Bool,
    Str,
}

pub struct Intrinsic {
    pub name: &'static str,
    pub params: &'static [Param],
    pub ret: Ret,
}

const fn intrinsic(name: &'static str, params: &'static [Param], ret: Ret) -> Intrinsic {
    Intrinsic { name, params, ret }
}

/// GUI intrinsics implemented by runtime/gui.c. These are the primitives the
/// `gwindow` package builds its window, canvas, and widget API on.
const TABLE: &[Intrinsic] = &[
    // Window lifecycle and events.
    intrinsic(
        "__gold_gui_open",
        &[Param::Str, Param::I64, Param::I64],
        Ret::I64,
    ),
    intrinsic("__gold_gui_close", &[Param::I64], Ret::Unit),
    intrinsic("__gold_gui_is_open", &[Param::I64], Ret::Bool),
    intrinsic("__gold_gui_set_title", &[Param::I64, Param::Str], Ret::Unit),
    intrinsic("__gold_gui_poll", &[Param::I64, Param::I64Array], Ret::I64),
    intrinsic("__gold_gui_key_state", &[Param::I64, Param::I64], Ret::Bool),
    intrinsic("__gold_gui_modifiers", &[Param::I64], Ret::I64),
    // Immediate-mode canvas drawing.
    intrinsic("__gold_gui_clear", &[Param::I64, Param::I64], Ret::Unit),
    intrinsic(
        "__gold_gui_fill_rect",
        &[
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
        ],
        Ret::Unit,
    ),
    intrinsic(
        "__gold_gui_draw_rect",
        &[
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
        ],
        Ret::Unit,
    ),
    intrinsic(
        "__gold_gui_draw_line",
        &[
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
        ],
        Ret::Unit,
    ),
    intrinsic(
        "__gold_gui_draw_circle",
        &[
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
        ],
        Ret::Unit,
    ),
    intrinsic(
        "__gold_gui_draw_text",
        &[
            Param::I64,
            Param::I64,
            Param::I64,
            Param::Str,
            Param::I64,
            Param::I64,
        ],
        Ret::Unit,
    ),
    intrinsic("__gold_gui_present", &[Param::I64], Ret::Unit),
    // Child widgets.
    intrinsic(
        "__gold_gui_label",
        &[
            Param::I64,
            Param::Str,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
        ],
        Ret::I64,
    ),
    intrinsic(
        "__gold_gui_button",
        &[
            Param::I64,
            Param::Str,
            Param::I64,
            Param::I64,
            Param::I64,
            Param::I64,
        ],
        Ret::I64,
    ),
    intrinsic(
        "__gold_gui_entry",
        &[Param::I64, Param::I64, Param::I64, Param::I64, Param::I64],
        Ret::I64,
    ),
    intrinsic(
        "__gold_gui_widget_move",
        &[Param::I64, Param::I64, Param::I64, Param::I64, Param::I64],
        Ret::Unit,
    ),
    intrinsic(
        "__gold_gui_widget_set_text",
        &[Param::I64, Param::Str],
        Ret::Unit,
    ),
    intrinsic("__gold_gui_widget_get_text", &[Param::I64], Ret::Str),
    intrinsic(
        "__gold_gui_widget_set_enabled",
        &[Param::I64, Param::I64],
        Ret::Unit,
    ),
    intrinsic("__gold_gui_widget_set_focus", &[Param::I64], Ret::Unit),
    // Portable sleep used for frame pacing.
    intrinsic("__gold_sleep_ms", &[Param::I64], Ret::Unit),
];

pub fn lookup(name: &str) -> Option<&'static Intrinsic> {
    TABLE.iter().find(|intrinsic| intrinsic.name == name)
}

pub fn param_type(param: Param) -> Type {
    match param {
        Param::Str => Type::Str,
        Param::I64 => Type::I64,
        Param::F64 => Type::F64,
        Param::I64Array => Type::ArrayI64,
    }
}

pub fn return_type(ret: Ret) -> Type {
    match ret {
        Ret::Unit => Type::Unit,
        Ret::I64 => Type::I64,
        Ret::F64 => Type::F64,
        Ret::Bool => Type::Bool,
        Ret::Str => Type::Str,
    }
}
