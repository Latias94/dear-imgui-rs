use crate::{
    CteError, CteResult, Position, Selection, error::c_string, sys, validation::duration_millis_i32,
};
use dear_imgui_rs::{
    KeyChord, Ui,
    ffi::{RawBox, RawCString},
};
use std::{
    cell::{Cell, UnsafeCell},
    ffi::{c_char, c_void},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
    rc::Rc,
    slice, str,
    time::Duration,
};

use crate::text_editor::TextEditor;

/// Whether a transaction inserted or deleted text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextChangeKind {
    Insert,
    Delete,
}

/// A text transaction view valid only for one callback invocation.
///
/// ```compile_fail
/// use dear_imgui_cte::TextChange;
///
/// fn extend_lifetime<'a>(change: TextChange<'a>) -> TextChange<'static> {
///     change
/// }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TextChange<'a> {
    pub kind: TextChangeKind,
    pub range: Selection,
    pub text: &'a str,
}

/// Copied line-decorator geometry for one render callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecoratorEvent {
    pub line: usize,
    pub width: f32,
    pub height: f32,
    pub glyph_size: [f32; 2],
}

/// Copied caret geometry and style for one render callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CaretEvent {
    pub glyph_position: [f32; 2],
    pub glyph_size: [f32; 2],
    pub visible: bool,
    pub color: u32,
    pub cursor: usize,
}

/// Copied document position for a context-menu or hover callback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PopupEvent {
    pub position: Position,
}

/// Copied geometry and palette color for one line-number render callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineNumberEvent {
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub digits: usize,
    /// Zero-based document line being rendered.
    pub line: usize,
    /// Zero-based document line containing the cursor.
    pub cursor_line: usize,
    pub color: u32,
}

type EmptyCallback = Box<dyn FnMut()>;
type CustomFunctionCallback = Box<dyn FnMut(KeyChord)>;
type TransactionCallback = Box<dyn for<'a> FnMut(TextChange<'a>)>;
type DecoratorCallback = Box<dyn FnMut(&Ui, DecoratorEvent)>;
type CaretCallback = Box<dyn FnMut(&Ui, CaretEvent)>;
type LineNumberCallback = Box<dyn FnMut(&Ui, LineNumberEvent)>;
type PopupCallback = Box<dyn FnMut(&Ui, PopupEvent)>;

pub(crate) type AutocompleteCallback = Box<dyn FnMut(std::ptr::NonNull<sys::AutoCompleteState>)>;

pub(crate) struct CallbackSlot<T> {
    invoking: Cell<bool>,
    callback: UnsafeCell<T>,
}

impl<T> CallbackSlot<T> {
    pub(crate) fn new(callback: T) -> Self {
        Self {
            invoking: Cell::new(false),
            callback: UnsafeCell::new(callback),
        }
    }

    /// Invokes the callback once, ignoring reentry into the same slot.
    ///
    /// # Safety
    ///
    /// `slot` must be null or point to a live slot accessible only on this thread. The call
    /// must not move or destroy the slot while it is executing.
    pub(crate) unsafe fn invoke(slot: *mut Self, invoke: impl FnOnce(&mut T)) {
        if slot.is_null() {
            return;
        }
        let invoking = unsafe { &(*slot).invoking };
        if invoking.replace(true) {
            return;
        }
        let _guard = InvocationGuard(invoking);
        let callback = UnsafeCell::raw_get(unsafe { &raw const (*slot).callback });
        invoke(unsafe { &mut *callback });
    }
}

struct InvocationGuard<'a>(&'a Cell<bool>);

impl Drop for InvocationGuard<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

struct ActiveUi {
    current: Cell<*const Ui>,
}

pub(crate) struct ActiveUiGuard {
    active: Rc<ActiveUi>,
    previous: *const Ui,
}

impl Drop for ActiveUiGuard {
    fn drop(&mut self) {
        self.active.current.set(self.previous);
    }
}

struct UiCallbackSlot<T> {
    active_ui: Rc<ActiveUi>,
    callback: CallbackSlot<T>,
}

impl<T> UiCallbackSlot<T> {
    fn new(active_ui: Rc<ActiveUi>, callback: T) -> Self {
        Self {
            active_ui,
            callback: CallbackSlot::new(callback),
        }
    }

    unsafe fn invoke(slot: *mut Self, invoke: impl FnOnce(&mut T, &Ui)) {
        if slot.is_null() {
            return;
        }
        let active_ui = unsafe { &(*slot).active_ui };
        let ui = active_ui.current.get();
        let Some(ui) = (unsafe { ui.as_ref() }) else {
            return;
        };
        unsafe { CallbackSlot::invoke(&raw mut (*slot).callback, |callback| invoke(callback, ui)) };
    }
}

pub(crate) struct CallbackRegistry {
    active_ui: Rc<ActiveUi>,
    change: Option<RawBox<CallbackSlot<EmptyCallback>>>,
    transaction: Option<RawBox<CallbackSlot<TransactionCallback>>>,
    decorator: Option<RawBox<UiCallbackSlot<DecoratorCallback>>>,
    caret: Option<RawBox<UiCallbackSlot<CaretCallback>>>,
    line_number: Option<RawBox<UiCallbackSlot<LineNumberCallback>>>,
    line_number_context: Option<RawBox<UiCallbackSlot<PopupCallback>>>,
    text_context: Option<RawBox<UiCallbackSlot<PopupCallback>>>,
    text_hover: Option<RawBox<UiCallbackSlot<PopupCallback>>>,
    language_change: Option<RawBox<CallbackSlot<EmptyCallback>>>,
    custom_function: Option<RawBox<CallbackSlot<CustomFunctionCallback>>>,
    pub(crate) autocomplete: Option<RawBox<CallbackSlot<AutocompleteCallback>>>,
}

impl CallbackRegistry {
    pub(crate) fn new() -> Self {
        Self {
            active_ui: Rc::new(ActiveUi {
                current: Cell::new(ptr::null()),
            }),
            change: None,
            transaction: None,
            decorator: None,
            caret: None,
            line_number: None,
            line_number_context: None,
            text_context: None,
            text_hover: None,
            language_change: None,
            custom_function: None,
            autocomplete: None,
        }
    }

    pub(crate) fn enter_ui(&self, ui: &Ui) -> ActiveUiGuard {
        let previous = self.active_ui.current.replace(ui);
        ActiveUiGuard {
            active: Rc::clone(&self.active_ui),
            previous,
        }
    }

    pub(crate) fn clear_owned(&mut self) {
        drop(std::mem::replace(self, Self::new()));
    }

    pub(crate) fn trie_conflict(&self) -> Option<&'static str> {
        if self.change.is_some() {
            Some("change callback")
        } else if self.language_change.is_some() {
            Some("language-change callback")
        } else if self.autocomplete.is_some() {
            Some("custom autocomplete")
        } else {
            None
        }
    }
}

impl TextEditor {
    /// Installs a delayed document-change callback.
    pub fn set_change_callback<F>(&mut self, delay: Duration, callback: F) -> CteResult<()>
    where
        F: FnMut() + 'static,
    {
        const OPERATION: &str = "TextEditor::set_change_callback";
        self.reject_trie_conflict(OPERATION)?;
        let delay_ms = duration_millis_i32(OPERATION, "delay", delay)?;
        self.clear_change_callback()?;
        let slot = RawBox::new(CallbackSlot::new(Box::new(callback) as EmptyCallback));
        let userdata = slot.as_ptr().cast();
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_text_editor_set_change_callback(
                raw,
                Some(change_trampoline),
                userdata,
                delay_ms,
            )
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.change = Some(slot);
        Ok(())
    }

    pub fn clear_change_callback(&mut self) -> CteResult<()> {
        if self.trie.is_some() {
            return Ok(());
        }
        const OPERATION: &str = "TextEditor::clear_change_callback";
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_text_editor_set_change_callback(raw, None, ptr::null_mut(), 0)
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.change = None;
        Ok(())
    }

    /// Returns whether a change callback is installed, including the built-in Trie callback.
    pub fn has_change_callback(&self) -> bool {
        self.with_context("TextEditor::has_change_callback", |raw| unsafe {
            sys::TextEditor_HasChangeCallback(raw)
        })
    }

    /// Installs a callback for each inserted or deleted transaction segment.
    ///
    /// Note that upstream `TextEditor::Transactions::undo` applies actions in reverse order to the
    /// document while emitting transaction callback entries in forward action order.
    pub fn set_transaction_callback<F>(&mut self, callback: F) -> CteResult<()>
    where
        F: for<'a> FnMut(TextChange<'a>) + 'static,
    {
        const OPERATION: &str = "TextEditor::set_transaction_callback";
        self.clear_transaction_callback()?;
        let slot = RawBox::new(CallbackSlot::new(Box::new(callback) as TransactionCallback));
        let userdata = slot.as_ptr().cast();
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_transaction_callback(
                raw,
                Some(transaction_trampoline),
                userdata,
            )
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.transaction = Some(slot);
        Ok(())
    }

    pub fn clear_transaction_callback(&mut self) -> CteResult<()> {
        const OPERATION: &str = "TextEditor::clear_transaction_callback";
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_transaction_callback(raw, None, ptr::null_mut())
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.transaction = None;
        Ok(())
    }

    pub fn has_transaction_callback(&self) -> bool {
        self.with_context("TextEditor::has_transaction_callback", |raw| unsafe {
            sys::TextEditor_HasTransactionCallback(raw)
        })
    }

    /// Installs a line decorator called while the editor is rendering.
    pub fn set_line_decorator<F>(&mut self, width: usize, callback: F) -> CteResult<()>
    where
        F: FnMut(&Ui, DecoratorEvent) + 'static,
    {
        const OPERATION: &str = "TextEditor::set_line_decorator";
        if width == 0 {
            return Err(CteError::InvalidValue {
                operation: OPERATION,
                parameter: "width",
                requirement: "greater than zero",
            });
        }
        self.clear_line_decorator()?;
        let slot = RawBox::new(UiCallbackSlot::new(
            Rc::clone(&self.callbacks.active_ui),
            Box::new(callback) as DecoratorCallback,
        ));
        let userdata = slot.as_ptr().cast();
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_line_decorator(raw, width, Some(decorator_trampoline), userdata)
        })?;
        check_status(OPERATION, status)?;
        self.invalidate_layout();
        self.callbacks.decorator = Some(slot);
        Ok(())
    }

    pub fn clear_line_decorator(&mut self) -> CteResult<()> {
        const OPERATION: &str = "TextEditor::clear_line_decorator";
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_line_decorator(raw, 0, None, ptr::null_mut())
        })?;
        check_status(OPERATION, status)?;
        self.invalidate_layout();
        self.callbacks.decorator = None;
        Ok(())
    }

    /// Installs a custom caret renderer called while the editor is rendering.
    pub fn set_custom_caret_callback<F>(&mut self, callback: F) -> CteResult<()>
    where
        F: FnMut(&Ui, CaretEvent) + 'static,
    {
        const OPERATION: &str = "TextEditor::set_custom_caret_callback";
        self.clear_custom_caret_callback()?;
        let slot = RawBox::new(UiCallbackSlot::new(
            Rc::clone(&self.callbacks.active_ui),
            Box::new(callback) as CaretCallback,
        ));
        let userdata = slot.as_ptr().cast();
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_custom_caret_callback(raw, Some(caret_trampoline), userdata)
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.caret = Some(slot);
        Ok(())
    }

    pub fn clear_custom_caret_callback(&mut self) -> CteResult<()> {
        const OPERATION: &str = "TextEditor::clear_custom_caret_callback";
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_custom_caret_callback(raw, None, ptr::null_mut())
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.caret = None;
        Ok(())
    }

    /// Installs a line-number renderer called during editor rendering.
    ///
    /// Submit drawing commands through the provided [`Ui`]. The event owns its geometry;
    /// no upstream draw-list pointer can escape the callback.
    pub fn set_custom_line_number_callback<F>(&mut self, callback: F) -> CteResult<()>
    where
        F: FnMut(&Ui, LineNumberEvent) + 'static,
    {
        const OPERATION: &str = "TextEditor::set_custom_line_number_callback";
        self.clear_custom_line_number_callback()?;
        let slot = RawBox::new(UiCallbackSlot::new(
            Rc::clone(&self.callbacks.active_ui),
            Box::new(callback) as LineNumberCallback,
        ));
        let userdata = slot.as_ptr().cast();
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_custom_line_number_callback(
                raw,
                Some(line_number_trampoline),
                userdata,
            )
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.line_number = Some(slot);
        Ok(())
    }

    pub fn clear_custom_line_number_callback(&mut self) -> CteResult<()> {
        const OPERATION: &str = "TextEditor::clear_custom_line_number_callback";
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_custom_line_number_callback(raw, None, ptr::null_mut())
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.line_number = None;
        Ok(())
    }

    pub fn has_custom_line_number_callback(&self) -> bool {
        self.with_context(
            "TextEditor::has_custom_line_number_callback",
            |raw| unsafe { sys::TextEditor_HasCustomLineNumberRenderer(raw) },
        )
    }

    /// Installs content for the popup opened by right-clicking a line number.
    ///
    /// The callback runs inside the open popup during editor rendering. Submit popup widgets
    /// through the provided [`Ui`]; [`PopupEvent::position`] identifies the clicked document line.
    pub fn set_line_number_context_callback<F>(&mut self, callback: F) -> CteResult<()>
    where
        F: FnMut(&Ui, PopupEvent) + 'static,
    {
        self.install_popup_callback(PopupKind::LineNumberContext, Box::new(callback))
    }

    pub fn clear_line_number_context_callback(&mut self) -> CteResult<()> {
        self.clear_popup_callback(PopupKind::LineNumberContext)
    }

    /// Installs content for the popup opened by right-clicking the text area.
    ///
    /// The callback runs inside the open popup during editor rendering. Submit popup widgets
    /// through the provided [`Ui`]; [`PopupEvent::position`] identifies the clicked position.
    pub fn set_text_context_callback<F>(&mut self, callback: F) -> CteResult<()>
    where
        F: FnMut(&Ui, PopupEvent) + 'static,
    {
        self.install_popup_callback(PopupKind::TextContext, Box::new(callback))
    }

    pub fn clear_text_context_callback(&mut self) -> CteResult<()> {
        self.clear_popup_callback(PopupKind::TextContext)
    }

    /// Installs content for the popup opened while a text glyph is hovered.
    ///
    /// The callback runs inside the open popup during editor rendering. Submit popup widgets
    /// through the provided [`Ui`]; [`PopupEvent::position`] identifies the hovered word start.
    pub fn set_text_hover_callback<F>(&mut self, callback: F) -> CteResult<()>
    where
        F: FnMut(&Ui, PopupEvent) + 'static,
    {
        self.install_popup_callback(PopupKind::TextHover, Box::new(callback))
    }

    pub fn clear_text_hover_callback(&mut self) -> CteResult<()> {
        self.clear_popup_callback(PopupKind::TextHover)
    }

    pub fn set_language_change_callback<F>(&mut self, callback: F) -> CteResult<()>
    where
        F: FnMut() + 'static,
    {
        const OPERATION: &str = "TextEditor::set_language_change_callback";
        self.reject_trie_conflict(OPERATION)?;
        self.clear_language_change_callback()?;
        let slot = RawBox::new(CallbackSlot::new(Box::new(callback) as EmptyCallback));
        let userdata = slot.as_ptr().cast();
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_language_change_callback(
                raw,
                Some(language_change_trampoline),
                userdata,
            )
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.language_change = Some(slot);
        Ok(())
    }

    pub fn clear_language_change_callback(&mut self) -> CteResult<()> {
        if self.trie.is_some() {
            return Ok(());
        }
        const OPERATION: &str = "TextEditor::clear_language_change_callback";
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_language_change_callback(raw, None, ptr::null_mut())
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.language_change = None;
        Ok(())
    }

    /// Installs a callback invoked whenever a key chord mapped to [`crate::EditorFunction::Custom`]
    /// is pressed while the editor is focused.
    pub fn set_custom_function_callback<F>(&mut self, callback: F) -> CteResult<()>
    where
        F: FnMut(KeyChord) + 'static,
    {
        const OPERATION: &str = "TextEditor::set_custom_function_callback";
        self.clear_custom_function_callback()?;
        let slot = RawBox::new(CallbackSlot::new(
            Box::new(callback) as CustomFunctionCallback
        ));
        let userdata = slot.as_ptr().cast();
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_custom_function_callback(
                raw,
                Some(custom_function_trampoline),
                userdata,
            )
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.custom_function = Some(slot);
        Ok(())
    }

    pub fn clear_custom_function_callback(&mut self) -> CteResult<()> {
        const OPERATION: &str = "TextEditor::clear_custom_function_callback";
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_set_custom_function_callback(raw, None, ptr::null_mut())
        })?;
        check_status(OPERATION, status)?;
        self.callbacks.custom_function = None;
        Ok(())
    }

    /// Calls `callback` synchronously for every known identifier.
    pub fn for_each_identifier<F>(&self, callback: F) -> CteResult<()>
    where
        F: FnMut(&str),
    {
        const OPERATION: &str = "TextEditor::for_each_identifier";
        let state = RawBox::new(CallbackSlot::new(callback));
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_iterate_identifiers(
                raw,
                Some(identifier_trampoline::<F>),
                state.as_ptr().cast(),
            )
        })?;
        check_status(OPERATION, status)
    }

    /// Replaces each single-line selection with the callback result.
    ///
    /// The selected upstream snapshot applies a multi-line selection filter more than
    /// once, so this safe wrapper rejects multi-line selections. All callback outputs
    /// are validated before the native transaction starts.
    pub fn filter_selections<F>(&mut self, mut callback: F) -> CteResult<()>
    where
        F: FnMut(&str) -> String,
    {
        const OPERATION: &str = "TextEditor::filter_selections";
        let (read_only, cursor_count) = self.try_with_context(OPERATION, |raw| unsafe {
            (
                sys::TextEditor_IsReadOnlyEnabled(raw),
                sys::TextEditor_GetNumberOfCursors(raw),
            )
        })?;
        if read_only {
            return Ok(());
        }

        let mut outputs = Vec::new();
        for cursor in 0..cursor_count {
            let selection = self.cursor_selection(cursor)?;
            if selection.start.line != selection.end.line {
                return Err(CteError::InvalidValue {
                    operation: OPERATION,
                    parameter: "selection",
                    requirement: "every selection must be contained within one line",
                });
            }

            let line = self.line_text(selection.end.line)?;
            if selection.end.column != 0 && !line.is_empty() {
                let input = self.cursor_text(cursor)?;
                let output = callback(&input);
                outputs.push((RawCString::new(c_string(OPERATION, &output)?), output.len()));
            }
        }

        self.apply_filter_outputs(OPERATION, false, outputs)
    }

    /// Replaces every document line with the callback result.
    ///
    /// Line filters cannot add or remove line breaks. All callback outputs are
    /// validated before the native transaction starts.
    pub fn filter_lines<F>(&mut self, mut callback: F) -> CteResult<()>
    where
        F: FnMut(&str) -> String,
    {
        const OPERATION: &str = "TextEditor::filter_lines";
        let (read_only, line_count) = self.try_with_context(OPERATION, |raw| unsafe {
            (
                sys::TextEditor_IsReadOnlyEnabled(raw),
                sys::TextEditor_GetLineCount(raw),
            )
        })?;
        if read_only {
            return Ok(());
        }

        let mut outputs = Vec::with_capacity(line_count);
        for line in 0..line_count {
            let input = self.line_text(line)?;
            let output = callback(&input);
            if output.contains(['\r', '\n']) {
                return Err(CteError::InvalidValue {
                    operation: OPERATION,
                    parameter: "callback output",
                    requirement: "must not contain line breaks",
                });
            }
            outputs.push((RawCString::new(c_string(OPERATION, &output)?), output.len()));
        }

        self.apply_filter_outputs(OPERATION, true, outputs)
    }

    /// Clears all safe callbacks and disables Trie autocomplete.
    pub fn clear_callbacks(&mut self) -> CteResult<()> {
        const OPERATION: &str = "TextEditor::clear_callbacks";
        self.disable_trie_autocomplete()?;
        let status = self.try_with_context(OPERATION, |raw| unsafe {
            sys::dear_imgui_cte_text_editor_clear_callbacks(raw)
        })?;
        check_status(OPERATION, status)?;
        self.invalidate_layout();
        self.callbacks.clear_owned();
        Ok(())
    }

    fn install_popup_callback(
        &mut self,
        kind: PopupKind,
        callback: PopupCallback,
    ) -> CteResult<()> {
        self.clear_popup_callback(kind)?;
        let slot = RawBox::new(UiCallbackSlot::new(
            Rc::clone(&self.callbacks.active_ui),
            callback,
        ));
        let userdata = slot.as_ptr().cast();
        let status = self.try_with_context(kind.set_operation(), |raw| unsafe {
            match kind {
                PopupKind::LineNumberContext => {
                    sys::dear_imgui_cte_set_line_number_context_callback(
                        raw,
                        Some(popup_trampoline),
                        userdata,
                    )
                }
                PopupKind::TextContext => sys::dear_imgui_cte_set_text_context_callback(
                    raw,
                    Some(popup_trampoline),
                    userdata,
                ),
                PopupKind::TextHover => sys::dear_imgui_cte_set_text_hover_callback(
                    raw,
                    Some(popup_trampoline),
                    userdata,
                ),
            }
        })?;
        check_status(kind.set_operation(), status)?;
        *kind.slot(&mut self.callbacks) = Some(slot);
        Ok(())
    }

    fn clear_popup_callback(&mut self, kind: PopupKind) -> CteResult<()> {
        let status = self.try_with_context(kind.clear_operation(), |raw| unsafe {
            match kind {
                PopupKind::LineNumberContext => {
                    sys::dear_imgui_cte_set_line_number_context_callback(raw, None, ptr::null_mut())
                }
                PopupKind::TextContext => {
                    sys::dear_imgui_cte_set_text_context_callback(raw, None, ptr::null_mut())
                }
                PopupKind::TextHover => {
                    sys::dear_imgui_cte_set_text_hover_callback(raw, None, ptr::null_mut())
                }
            }
        })?;
        check_status(kind.clear_operation(), status)?;
        *kind.slot(&mut self.callbacks) = None;
        Ok(())
    }

    fn apply_filter_outputs(
        &mut self,
        operation: &'static str,
        lines: bool,
        outputs: Vec<(RawCString, usize)>,
    ) -> CteResult<()> {
        let state = RawBox::new(FilterState {
            invoking: Cell::new(false),
            outputs,
            next: Cell::new(0),
        });
        let status = self.try_with_context(operation, |raw| unsafe {
            let callback: sys::DearImGuiCteFilterCallback = Some(filter_trampoline);
            let userdata = state.as_ptr().cast();
            if lines {
                sys::dear_imgui_cte_filter_lines(raw, callback, userdata)
            } else {
                sys::dear_imgui_cte_filter_selections(raw, callback, userdata)
            }
        })?;
        check_status(operation, status)?;
        let state = unsafe { state.as_ref_unchecked() };
        if state.next.get() != state.outputs.len() {
            return Err(CteError::NativeStatus {
                operation,
                status: sys::DearImGuiCteStatus_CallbackFailed as u32,
            });
        }
        self.invalidate_layout();
        Ok(())
    }

    pub(crate) fn reject_trie_conflict(&self, operation: &'static str) -> CteResult<()> {
        if self.trie.is_some() {
            return Err(CteError::CallbackConflict {
                operation,
                active: "Trie autocomplete",
            });
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum PopupKind {
    LineNumberContext,
    TextContext,
    TextHover,
}

impl PopupKind {
    fn set_operation(self) -> &'static str {
        match self {
            Self::LineNumberContext => "TextEditor::set_line_number_context_callback",
            Self::TextContext => "TextEditor::set_text_context_callback",
            Self::TextHover => "TextEditor::set_text_hover_callback",
        }
    }

    fn clear_operation(self) -> &'static str {
        match self {
            Self::LineNumberContext => "TextEditor::clear_line_number_context_callback",
            Self::TextContext => "TextEditor::clear_text_context_callback",
            Self::TextHover => "TextEditor::clear_text_hover_callback",
        }
    }

    fn slot(
        self,
        registry: &mut CallbackRegistry,
    ) -> &mut Option<RawBox<UiCallbackSlot<PopupCallback>>> {
        match self {
            Self::LineNumberContext => &mut registry.line_number_context,
            Self::TextContext => &mut registry.text_context,
            Self::TextHover => &mut registry.text_hover,
        }
    }
}

struct FilterState {
    invoking: Cell<bool>,
    outputs: Vec<(RawCString, usize)>,
    next: Cell<usize>,
}

pub(crate) fn check_status(
    operation: &'static str,
    status: sys::DearImGuiCteStatus,
) -> CteResult<()> {
    if status == sys::DearImGuiCteStatus_Ok {
        Ok(())
    } else {
        Err(CteError::NativeStatus {
            operation,
            status: status as u32,
        })
    }
}

pub(crate) fn abort_on_panic<R>(message: &'static str, f: impl FnOnce() -> R) -> R {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(value) => value,
        Err(_) => {
            eprintln!("{message}");
            std::process::abort();
        }
    }
}

unsafe extern "C" fn change_trampoline(userdata: *mut c_void) {
    abort_on_panic("dear-imgui-cte: panic in change callback", || unsafe {
        CallbackSlot::invoke(userdata.cast::<CallbackSlot<EmptyCallback>>(), |callback| {
            callback()
        });
    });
}

unsafe extern "C" fn language_change_trampoline(userdata: *mut c_void) {
    abort_on_panic(
        "dear-imgui-cte: panic in language-change callback",
        || unsafe {
            CallbackSlot::invoke(userdata.cast::<CallbackSlot<EmptyCallback>>(), |callback| {
                callback()
            });
        },
    );
}

unsafe extern "C" fn custom_function_trampoline(
    userdata: *mut c_void,
    keychord: sys::ImGuiKeyChord,
) {
    abort_on_panic(
        "dear-imgui-cte: panic in custom-function callback",
        || unsafe {
            let Some(key_chord) = KeyChord::try_from_raw(keychord) else {
                return;
            };
            CallbackSlot::invoke(
                userdata.cast::<CallbackSlot<CustomFunctionCallback>>(),
                |callback| callback(key_chord),
            );
        },
    );
}

unsafe extern "C" fn transaction_trampoline(
    userdata: *mut c_void,
    change: *const sys::DearImGuiCteChangeView,
) {
    abort_on_panic("dear-imgui-cte: panic in transaction callback", || unsafe {
        CallbackSlot::invoke(
            userdata.cast::<CallbackSlot<TransactionCallback>>(),
            |callback| {
                let Some(change) = change.as_ref() else {
                    return;
                };
                let text = callback_str(change.text, change.text_len, "transaction callback");
                callback(TextChange {
                    kind: if change.insert {
                        TextChangeKind::Insert
                    } else {
                        TextChangeKind::Delete
                    },
                    range: Selection::new(
                        Position::from_raw(change.start),
                        Position::from_raw(change.end),
                    ),
                    text,
                });
            },
        );
    });
}

unsafe extern "C" fn decorator_trampoline(userdata: *mut c_void, decorator: *mut sys::Decorator) {
    abort_on_panic(
        "dear-imgui-cte: panic in line-decorator callback",
        || unsafe {
            UiCallbackSlot::invoke(
                userdata.cast::<UiCallbackSlot<DecoratorCallback>>(),
                |callback, ui| {
                    let Some(decorator) = decorator.as_ref() else {
                        return;
                    };
                    callback(
                        ui,
                        DecoratorEvent {
                            line: decorator.line,
                            width: decorator.width,
                            height: decorator.height,
                            glyph_size: [decorator.glyphSize.x, decorator.glyphSize.y],
                        },
                    );
                },
            );
        },
    );
}

unsafe extern "C" fn caret_trampoline(userdata: *mut c_void, caret: *const sys::CustomCaret) {
    abort_on_panic(
        "dear-imgui-cte: panic in custom-caret callback",
        || unsafe {
            UiCallbackSlot::invoke(
                userdata.cast::<UiCallbackSlot<CaretCallback>>(),
                |callback, ui| {
                    let Some(caret) = caret.as_ref() else {
                        return;
                    };
                    callback(
                        ui,
                        CaretEvent {
                            glyph_position: [caret.glyphPos.x, caret.glyphPos.y],
                            glyph_size: [caret.glyphSize.x, caret.glyphSize.y],
                            visible: caret.caretVisible,
                            color: caret.caretColor,
                            cursor: caret.cursorIndex,
                        },
                    );
                },
            );
        },
    );
}

unsafe extern "C" fn popup_trampoline(userdata: *mut c_void, popup: *mut sys::PopupData) {
    abort_on_panic("dear-imgui-cte: panic in popup callback", || unsafe {
        UiCallbackSlot::invoke(
            userdata.cast::<UiCallbackSlot<PopupCallback>>(),
            |callback, ui| {
                let Some(popup) = popup.as_ref() else {
                    return;
                };
                callback(
                    ui,
                    PopupEvent {
                        position: Position::from_raw(popup.pos),
                    },
                );
            },
        );
    });
}

unsafe extern "C" fn line_number_trampoline(
    userdata: *mut c_void,
    number: *const sys::CustomLineNumber,
) {
    abort_on_panic(
        "dear-imgui-cte: panic in custom-line-number callback",
        || unsafe {
            UiCallbackSlot::invoke(
                userdata.cast::<UiCallbackSlot<LineNumberCallback>>(),
                |callback, ui| {
                    let Some(number) = number.as_ref() else {
                        return;
                    };
                    callback(
                        ui,
                        LineNumberEvent {
                            position: [number.pos.x, number.pos.y],
                            size: [number.size.x, number.size.y],
                            digits: number.digits,
                            line: number.lineNumber,
                            cursor_line: number.cursorLineNumber,
                            color: number.color,
                        },
                    );
                },
            );
        },
    );
}

unsafe extern "C" fn identifier_trampoline<F: FnMut(&str)>(
    userdata: *mut c_void,
    identifier: *const c_char,
    identifier_len: usize,
) {
    abort_on_panic("dear-imgui-cte: panic in identifier callback", || unsafe {
        CallbackSlot::invoke(userdata.cast::<CallbackSlot<F>>(), |callback| {
            let identifier = callback_str(identifier, identifier_len, "identifier callback");
            callback(identifier);
        });
    });
}

unsafe extern "C" fn filter_trampoline(
    userdata: *mut c_void,
    _input: *const c_char,
    _input_len: usize,
    output: *mut *const c_char,
    output_len: *mut usize,
) -> sys::DearImGuiCteStatus {
    let Some(state) = (unsafe { userdata.cast::<FilterState>().as_ref() }) else {
        return sys::DearImGuiCteStatus_NullArgument;
    };
    if output.is_null() || output_len.is_null() || state.invoking.replace(true) {
        return sys::DearImGuiCteStatus_CallbackFailed;
    }
    let _guard = InvocationGuard(&state.invoking);
    let next = state.next.get();
    let Some((value, len)) = state.outputs.get(next) else {
        return sys::DearImGuiCteStatus_CallbackFailed;
    };
    state.next.set(next + 1);
    unsafe {
        *output = value.as_ptr();
        *output_len = *len;
    }
    sys::DearImGuiCteStatus_Ok
}

unsafe fn callback_str<'a>(raw: *const c_char, len: usize, name: &str) -> &'a str {
    let bytes = unsafe { callback_bytes(raw, len) };
    match str::from_utf8(bytes) {
        Ok(value) => value,
        Err(_) => {
            eprintln!("dear-imgui-cte: invalid UTF-8 in {name}");
            std::process::abort();
        }
    }
}

unsafe fn callback_bytes<'a>(raw: *const c_char, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else if raw.is_null() {
        eprintln!("dear-imgui-cte: null pointer with non-zero callback length");
        std::process::abort();
    } else {
        unsafe { slice::from_raw_parts(raw.cast(), len) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn callback_trampoline_reentry_is_a_no_op_and_resets_after_return() {
        let calls = Rc::new(Cell::new(0));
        let calls_for_callback = Rc::clone(&calls);
        let userdata = Rc::new(Cell::new(ptr::null_mut()));
        let userdata_for_callback = Rc::clone(&userdata);
        let slot = RawBox::new(CallbackSlot::new(Box::new(move || {
            calls_for_callback.set(calls_for_callback.get() + 1);
            unsafe { change_trampoline(userdata_for_callback.get()) };
        }) as EmptyCallback));
        let native_userdata = slot.as_ptr().cast();
        userdata.set(native_userdata);

        let slot = std::hint::black_box(slot);
        unsafe { change_trampoline(native_userdata) };
        unsafe { change_trampoline(native_userdata) };
        drop(slot);

        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn identifier_trampoline_rejects_reentry_before_borrowing_the_callback() {
        type IdentifierCallback<'scope> = Box<dyn FnMut(&str) + 'scope>;

        let calls = Cell::new(0);
        let userdata = Cell::new(ptr::null_mut());
        let callback = Box::new(|identifier: &str| {
            calls.set(calls.get() + 1);
            unsafe {
                identifier_trampoline::<IdentifierCallback<'_>>(
                    userdata.get(),
                    identifier.as_ptr().cast(),
                    identifier.len(),
                )
            };
        }) as IdentifierCallback<'_>;
        let slot = RawBox::new(CallbackSlot::new(callback));
        userdata.set(slot.as_ptr().cast());

        let identifier = b"identifier";
        for _ in 0..2 {
            unsafe {
                identifier_trampoline::<IdentifierCallback<'_>>(
                    userdata.get(),
                    identifier.as_ptr().cast(),
                    identifier.len(),
                )
            };
        }

        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn ui_trampolines_copy_event_values_and_receive_the_active_ui() {
        use dear_imgui_rs::{Context, FramePrepareOptions};

        let transaction_seen = Rc::new(RefCell::new(None));
        let seen = Rc::clone(&transaction_seen);
        let transaction = RawBox::new(CallbackSlot::new(Box::new(move |event: TextChange<'_>| {
            *seen.borrow_mut() = Some((event.kind, event.range, event.text.to_owned()));
        }) as TransactionCallback));
        let transaction_text = "change";
        let raw_transaction = sys::DearImGuiCteChangeView {
            insert: false,
            start: Position::new(2, 3).into_raw(),
            end: Position::new(4, 5).into_raw(),
            text: transaction_text.as_ptr().cast(),
            text_len: transaction_text.len(),
        };
        unsafe { transaction_trampoline(transaction.as_ptr().cast(), &raw_transaction) };
        assert_eq!(
            transaction_seen.borrow().clone(),
            Some((
                TextChangeKind::Delete,
                Selection::new(Position::new(2, 3), Position::new(4, 5)),
                transaction_text.to_owned(),
            ))
        );

        let mut context = Context::create();
        context.prepare_frame(FramePrepareOptions::new([320.0, 240.0], 1.0 / 60.0));
        context
            .font_atlas()
            .try_claim_legacy_renderer()
            .unwrap()
            .build();
        let expected_context = context.id();
        let ui = context.frame();
        let registry = CallbackRegistry::new();
        let _active = registry.enter_ui(ui);

        let expected_decorator = DecoratorEvent {
            line: 7,
            width: 2.0,
            height: 18.0,
            glyph_size: [8.0, 16.0],
        };
        let decorator_seen = Rc::new(Cell::new(None));
        let seen = Rc::clone(&decorator_seen);
        let decorator = RawBox::new(UiCallbackSlot::new(
            Rc::clone(&registry.active_ui),
            Box::new(move |ui: &Ui, event: DecoratorEvent| {
                assert_eq!(ui.context_id(), expected_context);
                seen.set(Some(event));
            }) as DecoratorCallback,
        ));
        let mut raw_decorator = sys::Decorator {
            line: 7,
            width: 2.0,
            height: 18.0,
            glyphSize: [8.0, 16.0].into(),
            userData: ptr::null_mut(),
        };
        unsafe { decorator_trampoline(decorator.as_ptr().cast(), &mut raw_decorator) };
        assert_eq!(decorator_seen.get(), Some(expected_decorator));

        let expected_caret = CaretEvent {
            glyph_position: [10.0, 20.0],
            glyph_size: [8.0, 16.0],
            visible: true,
            color: 0x1122_3344,
            cursor: 3,
        };
        let caret_seen = Rc::new(Cell::new(None));
        let seen = Rc::clone(&caret_seen);
        let caret = RawBox::new(UiCallbackSlot::new(
            Rc::clone(&registry.active_ui),
            Box::new(move |_ui: &Ui, event: CaretEvent| seen.set(Some(event))) as CaretCallback,
        ));
        let raw_caret = sys::CustomCaret {
            drawList: ptr::null_mut(),
            glyphPos: [10.0, 20.0].into(),
            glyphSize: [8.0, 16.0].into(),
            caretVisible: true,
            caretColor: 0x1122_3344,
            cursorIndex: 3,
        };
        unsafe { caret_trampoline(caret.as_ptr().cast(), &raw_caret) };
        assert_eq!(caret_seen.get(), Some(expected_caret));

        let popup_seen = Rc::new(Cell::new(None));
        let seen = Rc::clone(&popup_seen);
        let popup = RawBox::new(UiCallbackSlot::new(
            Rc::clone(&registry.active_ui),
            Box::new(move |_ui: &Ui, event: PopupEvent| seen.set(Some(event.position)))
                as PopupCallback,
        ));
        let mut raw_popup = sys::PopupData {
            pos: Position::new(4, 5).into_raw(),
            userData: ptr::null_mut(),
        };
        unsafe { popup_trampoline(popup.as_ptr().cast(), &mut raw_popup) };
        assert_eq!(popup_seen.get(), Some(Position::new(4, 5)));

        drop(context.render_legacy());
    }
}
