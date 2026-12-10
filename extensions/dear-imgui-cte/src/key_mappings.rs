use crate::{
    CteError, CteResult, TextEditor, callbacks::check_status, context::CteContextBinding, sys,
};
use dear_imgui_rs::{Context, KeyChord};
use std::ptr::NonNull;

/// Predefined editor actions that can be bound to key chords in [`KeyMappings`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum EditorFunction {
    MoveUp,
    MoveUpAndSelect,
    MoveDown,
    MoveDownAndSelect,
    ShrinkSelections,
    GrowSelections,
    MoveLeft,
    MoveLeftAndSelect,
    MoveLeftFast,
    MoveLeftFastAndSelect,
    MoveRight,
    MoveRightAndSelect,
    MoveRightFast,
    MoveRightFastAndSelect,
    MovePageUp,
    MovePageUpAndSelect,
    MovePageDown,
    MovePageDownAndSelect,
    MoveToTop,
    MoveToTopAndSelect,
    MoveToBottom,
    MoveToBottomAndSelect,
    MoveToStartOfLine,
    MoveToStartOfLineAndSelect,
    MoveToEndOfLine,
    MoveToEndOfLineAndSelect,
    SelectAll,
    AddNextOccurrence,
    AddNextWholeWordOccurrence,
    SelectAllOccurrence,
    SelectAllWholeWordOccurrence,
    Cut,
    Copy,
    Paste,
    Undo,
    Redo,
    HandleDelete,
    HandleDeleteWholeWord,
    HandleBackspace,
    HandleBackspaceWholeWord,
    TriggerAutoComplete,
    RemoveSelectedLines,
    DeindentLines,
    IndentLines,
    MoveUpLines,
    MoveDownLines,
    ToggleComments,
    OpenFindReplace,
    FindAll,
    FindNext,
    ToggleInsertMode,
    HandleEnter,
    InsertLineBelow,
    InsertLineAbove,
    HandleTab,
    HandleEscape,
    Custom,
}

impl EditorFunction {
    pub(crate) const fn into_raw(self) -> sys::Function {
        match self {
            Self::MoveUp => sys::moveUp,
            Self::MoveUpAndSelect => sys::moveUpAndSelect,
            Self::MoveDown => sys::moveDown,
            Self::MoveDownAndSelect => sys::moveDownAndSelect,
            Self::ShrinkSelections => sys::shrinkSelections,
            Self::GrowSelections => sys::growSelections,
            Self::MoveLeft => sys::moveLeft,
            Self::MoveLeftAndSelect => sys::moveLeftAndSelect,
            Self::MoveLeftFast => sys::moveLeftFast,
            Self::MoveLeftFastAndSelect => sys::moveLeftFastAndSelect,
            Self::MoveRight => sys::moveRight,
            Self::MoveRightAndSelect => sys::moveRightAndSelect,
            Self::MoveRightFast => sys::moveRightFast,
            Self::MoveRightFastAndSelect => sys::moveRightFastAndSelect,
            Self::MovePageUp => sys::movePageUp,
            Self::MovePageUpAndSelect => sys::movePageUpAndSelect,
            Self::MovePageDown => sys::movePageDown,
            Self::MovePageDownAndSelect => sys::movePageDownAndSelect,
            Self::MoveToTop => sys::moveToTop,
            Self::MoveToTopAndSelect => sys::moveToTopAndSelect,
            Self::MoveToBottom => sys::moveToBottom,
            Self::MoveToBottomAndSelect => sys::moveToBottomAndSelect,
            Self::MoveToStartOfLine => sys::moveToStartOfLine,
            Self::MoveToStartOfLineAndSelect => sys::moveToStartOfLineAndSelect,
            Self::MoveToEndOfLine => sys::moveToEndOfLine,
            Self::MoveToEndOfLineAndSelect => sys::moveToEndOfLineAndSelect,
            Self::SelectAll => sys::selectAll,
            Self::AddNextOccurrence => sys::addNextOccurrence,
            Self::AddNextWholeWordOccurrence => sys::addNextWholeWordOccurrence,
            Self::SelectAllOccurrence => sys::selectAllOccurrence,
            Self::SelectAllWholeWordOccurrence => sys::selectAllWholeWordOccurrence,
            Self::Cut => sys::cut,
            Self::Copy => sys::copy,
            Self::Paste => sys::paste,
            Self::Undo => sys::undo,
            Self::Redo => sys::redo,
            Self::HandleDelete => sys::handleDelete,
            Self::HandleDeleteWholeWord => sys::handleDeleteWholeWord,
            Self::HandleBackspace => sys::handleBackspace,
            Self::HandleBackspaceWholeWord => sys::handleBackspaceWholeWord,
            Self::TriggerAutoComplete => sys::triggerAutoComplete,
            Self::RemoveSelectedLines => sys::removeSelectedLines,
            Self::DeindentLines => sys::deindentLines,
            Self::IndentLines => sys::indentLines,
            Self::MoveUpLines => sys::moveUpLines,
            Self::MoveDownLines => sys::moveDownLines,
            Self::ToggleComments => sys::toggleComments,
            Self::OpenFindReplace => sys::openFindReplace,
            Self::FindAll => sys::findAll,
            Self::FindNext => sys::findNext,
            Self::ToggleInsertMode => sys::toggleInsertMode,
            Self::HandleEnter => sys::handleEnter,
            Self::InsertLineBelow => sys::insertLineBelow,
            Self::InsertLineAbove => sys::insertLineAbove,
            Self::HandleTab => sys::handleTab,
            Self::HandleEscape => sys::handleEscape,
            Self::Custom => sys::custom,
        }
    }

    pub(crate) const fn from_raw(raw: sys::Function) -> Option<Self> {
        match raw {
            sys::moveUp => Some(Self::MoveUp),
            sys::moveUpAndSelect => Some(Self::MoveUpAndSelect),
            sys::moveDown => Some(Self::MoveDown),
            sys::moveDownAndSelect => Some(Self::MoveDownAndSelect),
            sys::shrinkSelections => Some(Self::ShrinkSelections),
            sys::growSelections => Some(Self::GrowSelections),
            sys::moveLeft => Some(Self::MoveLeft),
            sys::moveLeftAndSelect => Some(Self::MoveLeftAndSelect),
            sys::moveLeftFast => Some(Self::MoveLeftFast),
            sys::moveLeftFastAndSelect => Some(Self::MoveLeftFastAndSelect),
            sys::moveRight => Some(Self::MoveRight),
            sys::moveRightAndSelect => Some(Self::MoveRightAndSelect),
            sys::moveRightFast => Some(Self::MoveRightFast),
            sys::moveRightFastAndSelect => Some(Self::MoveRightFastAndSelect),
            sys::movePageUp => Some(Self::MovePageUp),
            sys::movePageUpAndSelect => Some(Self::MovePageUpAndSelect),
            sys::movePageDown => Some(Self::MovePageDown),
            sys::movePageDownAndSelect => Some(Self::MovePageDownAndSelect),
            sys::moveToTop => Some(Self::MoveToTop),
            sys::moveToTopAndSelect => Some(Self::MoveToTopAndSelect),
            sys::moveToBottom => Some(Self::MoveToBottom),
            sys::moveToBottomAndSelect => Some(Self::MoveToBottomAndSelect),
            sys::moveToStartOfLine => Some(Self::MoveToStartOfLine),
            sys::moveToStartOfLineAndSelect => Some(Self::MoveToStartOfLineAndSelect),
            sys::moveToEndOfLine => Some(Self::MoveToEndOfLine),
            sys::moveToEndOfLineAndSelect => Some(Self::MoveToEndOfLineAndSelect),
            sys::selectAll => Some(Self::SelectAll),
            sys::addNextOccurrence => Some(Self::AddNextOccurrence),
            sys::addNextWholeWordOccurrence => Some(Self::AddNextWholeWordOccurrence),
            sys::selectAllOccurrence => Some(Self::SelectAllOccurrence),
            sys::selectAllWholeWordOccurrence => Some(Self::SelectAllWholeWordOccurrence),
            sys::cut => Some(Self::Cut),
            sys::copy => Some(Self::Copy),
            sys::paste => Some(Self::Paste),
            sys::undo => Some(Self::Undo),
            sys::redo => Some(Self::Redo),
            sys::handleDelete => Some(Self::HandleDelete),
            sys::handleDeleteWholeWord => Some(Self::HandleDeleteWholeWord),
            sys::handleBackspace => Some(Self::HandleBackspace),
            sys::handleBackspaceWholeWord => Some(Self::HandleBackspaceWholeWord),
            sys::triggerAutoComplete => Some(Self::TriggerAutoComplete),
            sys::removeSelectedLines => Some(Self::RemoveSelectedLines),
            sys::deindentLines => Some(Self::DeindentLines),
            sys::indentLines => Some(Self::IndentLines),
            sys::moveUpLines => Some(Self::MoveUpLines),
            sys::moveDownLines => Some(Self::MoveDownLines),
            sys::toggleComments => Some(Self::ToggleComments),
            sys::openFindReplace => Some(Self::OpenFindReplace),
            sys::findAll => Some(Self::FindAll),
            sys::findNext => Some(Self::FindNext),
            sys::toggleInsertMode => Some(Self::ToggleInsertMode),
            sys::handleEnter => Some(Self::HandleEnter),
            sys::insertLineBelow => Some(Self::InsertLineBelow),
            sys::insertLineAbove => Some(Self::InsertLineAbove),
            sys::handleTab => Some(Self::HandleTab),
            sys::handleEscape => Some(Self::HandleEscape),
            sys::custom => Some(Self::Custom),
            _ => None,
        }
    }
}

/// One key-chord binding entry in [`KeyMappings`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct KeyMapping {
    pub key_chord: KeyChord,
    pub repeat: bool,
    pub function: EditorFunction,
}

impl KeyMapping {
    pub const fn new(key_chord: KeyChord, repeat: bool, function: EditorFunction) -> Self {
        Self {
            key_chord,
            repeat,
            function,
        }
    }
}

/// An owned key-mapping table for [`TextEditor`].
///
/// Key mappings control shortcuts such as find/replace, autocomplete triggering, cursor
/// navigation, and custom functions.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KeyMappings {
    entries: Vec<KeyMapping>,
}

impl KeyMappings {
    /// Creates an empty key-mapping table.
    pub fn empty() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Queries the upstream default key-mapping table for `context`.
    ///
    /// Binds `context` before querying upstream defaults so `Io::config_macosx_behaviors`
    /// selects the matching platform key bindings.
    pub fn defaults(context: &Context) -> CteResult<Self> {
        const OPERATION: &str = "KeyMappings::defaults";
        let binding = CteContextBinding::new(context)?;
        let native =
            binding.try_with_bound_context(OPERATION, NativeKeyMappings::create_default)??;
        native.to_rust(OPERATION)
    }

    /// Returns all configured key-mapping entries in order.
    pub fn entries(&self) -> &[KeyMapping] {
        &self.entries
    }

    /// Inserts or replaces the mapping for `key_chord`.
    pub fn insert(&mut self, key_chord: KeyChord, repeat: bool, function: EditorFunction) {
        self.remove(key_chord);
        self.entries
            .push(KeyMapping::new(key_chord, repeat, function));
    }

    /// Removes any mapping registered for `key_chord`.
    pub fn remove(&mut self, key_chord: KeyChord) {
        self.entries.retain(|entry| entry.key_chord != key_chord);
    }

    /// Removes every entry currently bound to `function`.
    pub fn remove_function(&mut self, function: EditorFunction) {
        self.entries.retain(|entry| entry.function != function);
    }

    pub(crate) fn with_native<R>(
        &self,
        operation: &'static str,
        f: impl FnOnce(*const sys::KeyMappings) -> R,
    ) -> CteResult<R> {
        let native = NativeKeyMappings::create_empty()?;
        for entry in &self.entries {
            let status = unsafe {
                sys::dear_imgui_cte_key_mappings_insert(
                    native.raw(),
                    entry.key_chord.raw(),
                    entry.repeat,
                    entry.function.into_raw(),
                )
            };
            check_status(operation, status)?;
        }
        Ok(f(native.raw()))
    }
}

struct NativeKeyMappings(NonNull<sys::KeyMappings>);

impl NativeKeyMappings {
    fn create_default() -> CteResult<Self> {
        NonNull::new(unsafe { sys::dear_imgui_cte_key_mappings_create_default() })
            .map(Self)
            .ok_or(CteError::CreationFailed {
                object: "KeyMappings",
            })
    }

    fn create_empty() -> CteResult<Self> {
        NonNull::new(unsafe { sys::dear_imgui_cte_key_mappings_create_empty() })
            .map(Self)
            .ok_or(CteError::CreationFailed {
                object: "KeyMappings",
            })
    }

    fn clone_from_editor(editor: *const sys::TextEditor) -> CteResult<Self> {
        NonNull::new(unsafe { sys::dear_imgui_cte_key_mappings_clone_from_editor(editor) })
            .map(Self)
            .ok_or(CteError::CreationFailed {
                object: "KeyMappings",
            })
    }

    fn raw(&self) -> *mut sys::KeyMappings {
        self.0.as_ptr()
    }

    fn to_rust(&self, operation: &'static str) -> CteResult<KeyMappings> {
        let count = unsafe { sys::dear_imgui_cte_key_mappings_count(self.raw()) };
        let mut entries = Vec::with_capacity(count);
        for index in 0..count {
            let mut raw_mapping = sys::KeyMapping::default();
            let status = unsafe {
                sys::dear_imgui_cte_key_mappings_get(self.raw(), index, &mut raw_mapping)
            };
            check_status(operation, status)?;
            let function =
                EditorFunction::from_raw(raw_mapping.function).ok_or(CteError::InvalidValue {
                    operation,
                    parameter: "function",
                    requirement: "a recognized TextEditor::Function enum value",
                })?;
            let key_chord =
                KeyChord::try_from_raw(raw_mapping.keychord).ok_or(CteError::InvalidValue {
                    operation,
                    parameter: "key_chord",
                    requirement: "a valid Dear ImGui key chord",
                })?;
            let repeat = (raw_mapping.flags & dear_imgui_rs::sys::ImGuiInputFlags_Repeat) != 0;
            entries.push(KeyMapping::new(key_chord, repeat, function));
        }
        Ok(KeyMappings { entries })
    }
}

impl Drop for NativeKeyMappings {
    fn drop(&mut self) {
        unsafe { sys::dear_imgui_cte_key_mappings_destroy(self.0.as_ptr()) };
    }
}

impl TextEditor {
    /// Returns an owned copy of the editor's current key mappings.
    pub fn key_mappings(&self) -> CteResult<KeyMappings> {
        const OPERATION: &str = "TextEditor::key_mappings";
        self.try_with_context(OPERATION, |raw| {
            let native = NativeKeyMappings::clone_from_editor(raw)?;
            native.to_rust(OPERATION)
        })?
    }

    /// Replaces the editor's key-mapping table.
    pub fn set_key_mappings(&mut self, mappings: &KeyMappings) -> CteResult<()> {
        const OPERATION: &str = "TextEditor::set_key_mappings";
        self.try_with_context(OPERATION, |raw| {
            mappings.with_native(OPERATION, |native| unsafe {
                sys::TextEditor_SetKeyMappings(raw, native)
            })
        })??;
        Ok(())
    }

    /// Resets the editor's key mappings to the upstream runtime defaults for the active context.
    pub fn reset_key_mappings(&mut self) -> CteResult<()> {
        self.try_with_context("TextEditor::reset_key_mappings", |raw| unsafe {
            sys::TextEditor_ResetKeyMappings(raw)
        })
    }
}
