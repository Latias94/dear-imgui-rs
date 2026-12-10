mod config;
mod editing;
mod render;

pub use render::TextEditorRenderer;

use crate::{
    CteError, CteResult, Language, Palette, PaletteColor, Position, Selection, VisualPosition,
    callbacks::CallbackRegistry, context::CteContextBinding, error::c_string, sys,
};
use dear_imgui_rs::{Context, ContextId};
use std::{
    ffi::{CStr, c_char},
    marker::PhantomData,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    ptr::NonNull,
    rc::Rc,
};

/// An owned, context-bound ImGuiColorTextEdit editor.
///
/// Editing and rendering bind the originating Dear ImGui context. The editor
/// retains the allocator thread through destruction, even if its context ends first.
pub struct TextEditor {
    raw: NonNull<sys::TextEditor>,
    binding: CteContextBinding,
    pub(crate) callbacks: CallbackRegistry,
    pub(crate) trie: Option<NonNull<sys::TrieAutoComplete>>,
    pub(crate) layout_ready: bool,
    pub(crate) rendered_frame: Option<usize>,
    pub(crate) aggregation_depth: usize,
    _not_send_sync: PhantomData<Rc<()>>,
}

impl TextEditor {
    /// Creates an editor bound to `context`.
    pub fn try_create(context: &Context) -> CteResult<Self> {
        let binding = CteContextBinding::new(context)?;
        let raw = binding.try_with_bound_context("TextEditor::try_create", || unsafe {
            sys::dear_imgui_cte_text_editor_create()
        })?;
        let raw = NonNull::new(raw).ok_or(CteError::CreationFailed {
            object: "TextEditor",
        })?;
        Ok(Self {
            raw,
            binding,
            callbacks: CallbackRegistry::new(),
            trie: None,
            layout_ready: false,
            rendered_frame: None,
            aggregation_depth: 0,
            _not_send_sync: PhantomData,
        })
    }

    /// Creates an editor and panics if native allocation fails.
    pub fn create(context: &Context) -> Self {
        Self::try_create(context).expect("failed to create cimCTE TextEditor")
    }

    /// Returns the stable identity of the owning Dear ImGui context.
    pub fn context_id(&self) -> ContextId {
        self.binding.id()
    }

    /// Returns the raw editor pointer.
    ///
    /// # Safety
    ///
    /// The pointer may only be used while the owning Dear ImGui context is current. The
    /// caller must preserve every cimCTE precondition, ownership and pointer-lifetime rule,
    /// and invariant relied on by this safe wrapper. In particular, the caller must not
    /// destroy the editor, retain borrowed native pointers, install callbacks, set invalid
    /// configuration values, or call `TextEditor_SetImGuiContext` through this pointer.
    pub unsafe fn as_raw(&self) -> *mut sys::TextEditor {
        self.raw_ptr()
    }

    /// Replaces the entire document.
    pub fn set_text(&mut self, text: &str) -> CteResult<()> {
        let text = c_string("TextEditor::set_text", text)?;
        self.try_with_context("TextEditor::set_text", |raw| unsafe {
            sys::TextEditor_SetText_std_string_view(raw, text.as_ptr())
        })?;
        self.aggregation_depth = 0;
        self.invalidate_layout();
        Ok(())
    }

    /// Returns an owned copy of the complete document.
    ///
    /// Preserves existing trailing newlines without adding the terminal newline
    /// synthesized by upstream's file-oriented `GetText` serialization.
    pub fn text(&self) -> CteResult<String> {
        self.try_with_context("TextEditor::text", |raw| unsafe {
            // Upstream normalizes an out-of-range line to the document end.
            let end = Position::new(sys::TextEditor_GetLineCount(raw), 0);
            copy_c_string(
                "TextEditor::text",
                sys::TextEditor_GetSectionText_DocPos(
                    raw,
                    Position::default().into_raw(),
                    end.into_raw(),
                ),
            )
        })?
    }

    /// Returns an owned copy of the selected text for one cursor.
    pub fn cursor_text(&self, cursor: usize) -> CteResult<String> {
        self.try_with_context("TextEditor::cursor_text", |raw| unsafe {
            validate_cursor(raw, "TextEditor::cursor_text", cursor)?;
            copy_c_string(
                "TextEditor::cursor_text",
                sys::TextEditor_GetCursorText(raw, cursor),
            )
        })?
    }

    /// Returns an owned copy of one document line.
    pub fn line_text(&self, line: usize) -> CteResult<String> {
        self.try_with_context("TextEditor::line_text", |raw| unsafe {
            validate_line(raw, "TextEditor::line_text", line)?;
            copy_c_string(
                "TextEditor::line_text",
                sys::TextEditor_GetLineText(raw, line),
            )
        })?
    }

    /// Returns an owned copy of a document selection.
    pub fn section_text(&self, selection: Selection) -> CteResult<String> {
        self.try_with_context("TextEditor::section_text", |raw| unsafe {
            validate_selection(raw, "TextEditor::section_text", selection)?;
            copy_c_string(
                "TextEditor::section_text",
                sys::TextEditor_GetSectionText_DocSelection(raw, selection.into_raw()),
            )
        })?
    }

    /// Replaces the entire document as an undoable transaction that notifies callbacks.
    ///
    /// Has no effect while the editor is read-only.
    pub fn replace_all_text(&mut self, text: &str) -> CteResult<()> {
        let text = c_string("TextEditor::replace_all_text", text)?;
        self.try_with_context("TextEditor::replace_all_text", |raw| unsafe {
            sys::TextEditor_ReplaceAllText(raw, text.as_ptr())
        })?;
        self.invalidate_layout();
        Ok(())
    }

    /// Replaces a document selection.
    pub fn replace_section(&mut self, selection: Selection, text: &str) -> CteResult<()> {
        let text = c_string("TextEditor::replace_section", text)?;
        self.try_with_context("TextEditor::replace_section", |raw| unsafe {
            validate_selection(raw, "TextEditor::replace_section", selection)?;
            sys::TextEditor_ReplaceSectionText_DocSelection(
                raw,
                selection.into_raw(),
                text.as_ptr(),
            );
            Ok(())
        })?
        .map(|_| self.invalidate_layout())
    }

    /// Inserts UTF-8 text at a document position as an undoable transaction.
    ///
    /// Has no effect while the editor is read-only.
    pub fn insert_section_text(&mut self, position: Position, text: &str) -> CteResult<()> {
        let text = c_string("TextEditor::insert_section_text", text)?;
        self.try_with_context("TextEditor::insert_section_text", |raw| unsafe {
            validate_position(raw, "TextEditor::insert_section_text", position)?;
            sys::TextEditor_InsertSectionText(raw, position.into_raw(), text.as_ptr());
            Ok(())
        })?
        .map(|_| self.invalidate_layout())
    }

    /// Removes all document text.
    pub fn clear_text(&mut self) {
        self.with_context("TextEditor::clear_text", |raw| unsafe {
            sys::TextEditor_ClearText(raw)
        });
        self.aggregation_depth = 0;
        self.invalidate_layout();
    }

    pub fn is_empty(&self) -> bool {
        self.with_context("TextEditor::is_empty", |raw| unsafe {
            sys::TextEditor_IsEmpty(raw)
        })
    }

    pub fn line_count(&self) -> usize {
        self.with_context("TextEditor::line_count", |raw| unsafe {
            sys::TextEditor_GetLineCount(raw)
        })
    }

    /// Sets a built-in language, or disables language-aware behavior with `None`.
    pub fn set_language(&mut self, language: Option<Language>) {
        let language = language.map_or(std::ptr::null(), Language::as_raw);
        self.with_context("TextEditor::set_language", |raw| unsafe {
            sys::TextEditor_SetLanguage(raw, language)
        });
        self.invalidate_layout();
    }

    /// Returns the selected built-in language.
    pub fn language(&self) -> Option<Language> {
        self.with_context("TextEditor::language", |raw| unsafe {
            Language::from_raw(sys::TextEditor_GetLanguage(raw))
        })
    }

    pub fn has_language(&self) -> bool {
        self.with_context("TextEditor::has_language", |raw| unsafe {
            sys::TextEditor_HasLanguage(raw)
        })
    }

    /// Returns an owned copy of the current language name.
    pub fn language_name(&self) -> CteResult<String> {
        self.try_with_context("TextEditor::language_name", |raw| unsafe {
            copy_c_string(
                "TextEditor::language_name",
                sys::TextEditor_GetLanguageName(raw),
            )
        })?
    }

    /// Copies a Rust palette into the editor.
    pub fn set_palette(&mut self, palette: &Palette) -> CteResult<()> {
        self.try_with_context("TextEditor::set_palette", |raw| {
            palette.with_native(|native| unsafe { sys::TextEditor_SetPalette(raw, native) })
        })??;
        self.invalidate_layout();
        Ok(())
    }

    /// Returns an owned copy of the editor palette.
    pub fn palette(&self) -> Palette {
        self.with_context("TextEditor::palette", |raw| unsafe {
            Palette::copy_from_raw(sys::TextEditor_GetPalette(raw))
        })
    }

    /// Returns the syntax highlight color at `position`.
    pub fn color_at(&self, position: Position) -> CteResult<PaletteColor> {
        const OPERATION: &str = "TextEditor::color_at";
        self.try_with_context(OPERATION, |raw| unsafe {
            validate_position(raw, OPERATION, position)?;
            let color = sys::TextEditor_GetColor(raw, position.into_raw());
            PaletteColor::from_raw(color).ok_or(CteError::InvalidValue {
                operation: OPERATION,
                parameter: "color",
                requirement: "a valid TextEditor::Color palette slot",
            })
        })?
    }

    /// Returns whether `position` lies within the current document bounds.
    pub fn is_valid_position(&self, position: Position) -> bool {
        self.with_context("TextEditor::is_valid_position", |raw| unsafe {
            sys::TextEditor_IsValidPos_DocPos(raw, position.into_raw())
        })
    }

    /// Clamps `position` into the current document bounds.
    pub fn normalize_position(&self, position: Position) -> Position {
        self.with_context("TextEditor::normalize_position", |raw| unsafe {
            Position::from_raw(sys::TextEditor_NormalizePos_DocPos(
                raw,
                position.into_raw(),
            ))
        })
    }

    /// Returns whether `position` lies within the current visual layout bounds.
    ///
    /// Returns `false` until the editor has produced a visible layout and after any document or
    /// layout invalidation.
    pub fn is_valid_visual_position(&self, position: VisualPosition) -> bool {
        if !self.layout_ready {
            return false;
        }
        self.with_context("TextEditor::is_valid_visual_position", |raw| unsafe {
            sys::TextEditor_IsValidPos_VisPos(raw, position.into_raw())
        })
    }

    /// Clamps `position` into the current visual layout bounds.
    ///
    /// Returns [`VisualPosition::default`] until the editor has produced a visible layout and
    /// after any document or layout invalidation.
    pub fn normalize_visual_position(&self, position: VisualPosition) -> VisualPosition {
        if !self.layout_ready {
            return VisualPosition::default();
        }
        self.with_context("TextEditor::normalize_visual_position", |raw| unsafe {
            VisualPosition::from_raw(sys::TextEditor_NormalizePos_VisPos(
                raw,
                position.into_raw(),
            ))
        })
    }

    pub(crate) fn with_context<R>(
        &self,
        operation: &'static str,
        f: impl FnOnce(*mut sys::TextEditor) -> R,
    ) -> R {
        self.try_with_context(operation, f)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    pub(crate) fn try_with_context<R>(
        &self,
        operation: &'static str,
        f: impl FnOnce(*mut sys::TextEditor) -> R,
    ) -> CteResult<R> {
        let raw = self.raw_ptr();
        self.binding.try_with_bound_context(operation, || f(raw))
    }

    pub(crate) fn raw_ptr(&self) -> *mut sys::TextEditor {
        self.raw.as_ptr()
    }

    pub(crate) fn invalidate_layout(&mut self) {
        self.layout_ready = false;
        self.rendered_frame = None;
    }
}

impl Drop for TextEditor {
    fn drop(&mut self) {
        let raw = self.raw;
        let trie = self.trie.take();
        let callbacks = &mut self.callbacks;
        let mut callback_panic = None;
        self.binding.destroy(|| unsafe {
            if let Some(trie) = trie {
                let _ = sys::dear_imgui_cte_text_editor_reset_autocomplete(raw.as_ptr());
                sys::TrieAutoComplete_Disconnect(trie.as_ptr());
                sys::TrieAutoComplete_destroy(trie.as_ptr());
            }
            let cleared = sys::dear_imgui_cte_text_editor_clear_callbacks(raw.as_ptr())
                == sys::DearImGuiCteStatus_Ok;
            let mut release_callbacks =
                || catch_unwind(AssertUnwindSafe(|| callbacks.clear_owned())).err();
            if cleared {
                callback_panic = release_callbacks();
            }
            sys::dear_imgui_cte_text_editor_destroy(raw.as_ptr());
            if !cleared {
                callback_panic = release_callbacks();
            }
        });
        if let Some(payload) = callback_panic {
            resume_unwind(payload);
        }
    }
}

unsafe fn copy_c_string(operation: &'static str, raw: *const c_char) -> CteResult<String> {
    if raw.is_null() {
        return Err(CteError::NullResult { operation });
    }
    let value = unsafe { CStr::from_ptr(raw) };
    value
        .to_str()
        .map(str::to_owned)
        .map_err(|source| CteError::InvalidUtf8 { operation, source })
}

unsafe fn validate_line(
    raw: *mut sys::TextEditor,
    operation: &'static str,
    line: usize,
) -> CteResult<()> {
    let line_count = unsafe { sys::TextEditor_GetLineCount(raw) };
    if line >= line_count {
        return Err(CteError::LineOutOfBounds {
            operation,
            line,
            line_count,
        });
    }
    Ok(())
}

unsafe fn validate_cursor(
    raw: *mut sys::TextEditor,
    operation: &'static str,
    cursor: usize,
) -> CteResult<()> {
    let cursor_count = unsafe { sys::TextEditor_GetNumberOfCursors(raw) };
    if cursor >= cursor_count {
        return Err(CteError::CursorOutOfBounds {
            operation,
            cursor,
            cursor_count,
        });
    }
    Ok(())
}

pub(crate) unsafe fn validate_position(
    raw: *mut sys::TextEditor,
    operation: &'static str,
    position: Position,
) -> CteResult<()> {
    unsafe { validate_line(raw, operation, position.line)? };
    let line =
        unsafe { copy_c_string(operation, sys::TextEditor_GetLineText(raw, position.line))? };
    let column_count = line.chars().count();
    if position.column > column_count {
        return Err(CteError::ColumnOutOfBounds {
            operation,
            line: position.line,
            column: position.column,
            column_count,
        });
    }
    Ok(())
}

unsafe fn validate_selection(
    raw: *mut sys::TextEditor,
    operation: &'static str,
    selection: Selection,
) -> CteResult<()> {
    if !selection.is_ordered() {
        return Err(CteError::ReversedSelection { operation });
    }
    unsafe {
        validate_position(raw, operation, selection.start)?;
        validate_position(raw, operation, selection.end)
    }
}
