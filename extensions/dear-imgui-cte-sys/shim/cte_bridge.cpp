#include "imgui.h"
#include "imgui_internal.h"
#include "ImGuiColorTextEdit/TextEditor.h"
#include "ImGuiColorTextEdit/TextDiff.h"
#include "ImGuiColorTextEdit/extras/TrieAutoComplete.h"
#include "ImGuiColorTextEdit/example/dejavu.h"
#include "cte_bridge.h"

#include <chrono>
#include <limits>
#include <memory>
#include <new>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#if defined(__cpp_exceptions) || defined(_CPPUNWIND)
#define CTE_TRY try
#define CTE_CATCH(...) catch (...) { __VA_ARGS__ }
#else
#define CTE_TRY
#define CTE_CATCH(...)
#endif
#define CTE_CATCH_STATUS CTE_CATCH(return DearImGuiCteStatus_CallbackFailed;)

struct DearImGuiCteAutocompleteConfig {
    TextEditor::AutoCompleteConfig value;
    DearImGuiCteAutocompleteCallback callback = nullptr;
    void* callback_userdata = nullptr;
};

namespace {

// Glyph is mirrored by the sys crate because its enums use one-byte storage.
struct CteGlyph {
    uint32_t codepoint;
    uint8_t color;
    uint8_t break_option;
    uint8_t columns;
    uint32_t squiggle;
};

static_assert(sizeof(TextEditor::Glyph) == sizeof(CteGlyph));
static_assert(alignof(TextEditor::Glyph) == alignof(CteGlyph));
static_assert(offsetof(TextEditor::Glyph, codepoint) == offsetof(CteGlyph, codepoint));
static_assert(offsetof(TextEditor::Glyph, color) == offsetof(CteGlyph, color));
static_assert(offsetof(TextEditor::Glyph, breakOption) == offsetof(CteGlyph, break_option));
static_assert(offsetof(TextEditor::Glyph, columns) == offsetof(CteGlyph, columns));
static_assert(offsetof(TextEditor::Glyph, squiggle) == offsetof(CteGlyph, squiggle));
static_assert(static_cast<int>(TextEditor::Color::qualifiedSeparator) == 8);
static_assert(static_cast<int>(TextEditor::Color::currentLineHighlight) == 22);
static_assert(static_cast<int>(TextEditor::Color::currentLineHighlightBorder) == 23);
static_assert(static_cast<int>(TextEditor::Color::customColor1) == 24);
static_assert(static_cast<int>(TextEditor::Color::customColor9) == 32);
static_assert(static_cast<int>(TextEditor::Color::count) == 33);

bool valid_bytes(const char* data, size_t length) noexcept {
    return data != nullptr || length == 0;
}

bool valid_key_chord(ImGuiKeyChord keychord) noexcept {
    const ImGuiKey key = static_cast<ImGuiKey>(keychord & ~ImGuiMod_Mask_);
    const ImGuiKey mods = static_cast<ImGuiKey>(keychord & ImGuiMod_Mask_);
    if (key == ImGuiKey_None) {
        return mods == ImGuiMod_Ctrl || mods == ImGuiMod_Shift ||
               mods == ImGuiMod_Alt || mods == ImGuiMod_Super;
    }
    return key >= ImGuiKey_NamedKey_BEGIN && key < ImGuiKey_NamedKey_END;
}

class DearImGuiCteBridgeTextEditor final : public TextEditor {
public:
    void reset_autocomplete() {
        autocomplete = AutoComplete{};
    }

    void cancel_transaction_aggregation() noexcept {
        transactions.cancelAggregation();
    }

    void set_change_callback(std::function<void()> callback, int delay_ms) {
        delayedChangeDetected = false;
        delayedChangeReportTime = std::chrono::system_clock::time_point{};
        SetChangeCallback(std::move(callback), delay_ms);
    }

    void clear_callbacks() {
        set_change_callback(nullptr, 0);
        SetTransactionCallback(nullptr);
        SetInsertor(nullptr);
        SetDeletor(nullptr);
        ClearLineDecorator();
        ClearCustomCaretRenderer();
        ClearCustomLineNumberRenderer();
        ClearLineNumberContextMenuCallback();
        ClearTextContextMenuCallback();
        ClearTextHoverCallback();
        SetLanguageChangedCallback(nullptr);
        SetCustomFunctionCallback(nullptr);
        reset_autocomplete();
    }
};

DearImGuiCteBridgeTextEditor* bridge_editor(TextEditor* editor) noexcept {
    return static_cast<DearImGuiCteBridgeTextEditor*>(editor);
}

} // namespace

TextEditor* dear_imgui_cte_text_editor_create(void) noexcept CTE_TRY {
    std::unique_ptr<void, decltype(&ImGui::MemFree)> storage(
        IM_ALLOC(sizeof(DearImGuiCteBridgeTextEditor)), ImGui::MemFree);
    if (!storage) {
        return nullptr;
    }
    auto* editor = ::new (storage.get()) DearImGuiCteBridgeTextEditor();
    storage.release();
    return editor;
} CTE_CATCH(return nullptr;)

void dear_imgui_cte_text_editor_destroy(TextEditor* editor) noexcept CTE_TRY {
    IM_DELETE(bridge_editor(editor));
} CTE_CATCH()

DearImGuiCteStatus dear_imgui_cte_text_editor_set_change_callback(
    TextEditor* editor,
    DearImGuiCteChangeCallback callback,
    void* userdata,
    int delay_ms) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (delay_ms < 0) {
        return DearImGuiCteStatus_InvalidValue;
    }
    if (callback == nullptr) {
        bridge_editor(editor)->set_change_callback(nullptr, delay_ms);
    } else {
        bridge_editor(editor)->set_change_callback(
            [callback, userdata]() { callback(userdata); },
            delay_ms);
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_text_editor_reset_autocomplete(
    TextEditor* editor) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    bridge_editor(editor)->reset_autocomplete();
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_text_editor_clear_callbacks(
    TextEditor* editor) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    bridge_editor(editor)->clear_callbacks();
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_text_editor_cancel_transaction_aggregation(
    TextEditor* editor) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    bridge_editor(editor)->cancel_transaction_aggregation();
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_change_callback(
    TextEditor* editor,
    DearImGuiCteChangeCallback callback,
    void* userdata,
    int delay_ms) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (delay_ms < 0) {
        return DearImGuiCteStatus_InvalidValue;
    }
    if (callback == nullptr) {
        editor->SetChangeCallback(nullptr, delay_ms);
    } else {
        editor->SetChangeCallback([callback, userdata]() { callback(userdata); }, delay_ms);
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_transaction_callback(
    TextEditor* editor,
    DearImGuiCteTransactionCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->SetTransactionCallback(nullptr);
    } else {
        editor->SetTransactionCallback(
            [callback, userdata](const TextEditor::Changes& changes) {
                for (const auto& change : changes) {
                    const DearImGuiCteChangeView view{
                        change.insert,
                        {change.start.line, change.start.index},
                        {change.end.line, change.end.index},
                        change.text.data(),
                        change.text.size(),
                    };
                    callback(userdata, &view);
                }
            });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_insert_callback(
    TextEditor* editor,
    DearImGuiCteInsertCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->SetInsertor(nullptr);
    } else {
        editor->SetInsertor(
            [callback, userdata](size_t line) { return callback(userdata, line); });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_delete_callback(
    TextEditor* editor,
    DearImGuiCteDeleteCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->SetDeletor(nullptr);
    } else {
        editor->SetDeletor([callback, userdata](size_t line, void* line_data) {
            callback(userdata, line, line_data);
        });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_iterate_line_data(
    TextEditor* editor,
    DearImGuiCteLineDataCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr || callback == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    editor->IterateUserData([callback, userdata](size_t line, void* line_data) {
        callback(userdata, line, line_data);
    });
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_line_decorator(
    TextEditor* editor,
    size_t width,
    DearImGuiCteDecoratorCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->ClearLineDecorator();
    } else {
        editor->SetLineDecorator(
            width,
            [callback, userdata](TextEditor::Decorator& decorator) {
                callback(userdata, &decorator);
            });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_custom_caret_callback(
    TextEditor* editor,
    DearImGuiCteCaretCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->ClearCustomCaretRenderer();
    } else {
        editor->SetCustomCaretRenderer(
            [callback, userdata](const TextEditor::CustomCaret& caret) {
                callback(userdata, &caret);
            });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_custom_line_number_callback(
    TextEditor* editor,
    DearImGuiCteLineNumberCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->ClearCustomLineNumberRenderer();
    } else {
        editor->SetCustomLineNumberRenderer(
            [callback, userdata](const TextEditor::CustomLineNumber& number) {
                callback(userdata, &number);
            });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_line_number_context_callback(
    TextEditor* editor,
    DearImGuiCtePopupCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->ClearLineNumberContextMenuCallback();
    } else {
        editor->SetLineNumberContextMenuCallback(
            [callback, userdata](TextEditor::PopupData& popup) {
                callback(userdata, &popup);
            });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_text_context_callback(
    TextEditor* editor,
    DearImGuiCtePopupCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->ClearTextContextMenuCallback();
    } else {
        editor->SetTextContextMenuCallback(
            [callback, userdata](TextEditor::PopupData& popup) {
                callback(userdata, &popup);
            });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_text_hover_callback(
    TextEditor* editor,
    DearImGuiCtePopupCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->ClearTextHoverCallback();
    } else {
        editor->SetTextHoverCallback(
            [callback, userdata](TextEditor::PopupData& popup) {
                callback(userdata, &popup);
            });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_language_change_callback(
    TextEditor* editor,
    DearImGuiCteChangeCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->SetLanguageChangedCallback(nullptr);
    } else {
        editor->SetLanguageChangedCallback([callback, userdata]() { callback(userdata); });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_set_custom_function_callback(
    TextEditor* editor,
    DearImGuiCteCustomFunctionCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (callback == nullptr) {
        editor->SetCustomFunctionCallback(nullptr);
    } else {
        editor->SetCustomFunctionCallback([callback, userdata](ImGuiKeyChord keychord) {
            callback(userdata, keychord);
        });
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_iterate_identifiers(
    TextEditor* editor,
    DearImGuiCteIdentifierCallback callback,
    void* userdata) noexcept CTE_TRY {
    if (editor == nullptr || callback == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    editor->IterateIdentifiers([callback, userdata](const std::string& identifier) {
        callback(userdata, identifier.data(), identifier.size());
    });
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

namespace {

DearImGuiCteStatus filter_text(
    TextEditor* editor,
    DearImGuiCteFilterCallback callback,
    void* userdata,
    bool lines) {
    if (editor == nullptr || callback == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    DearImGuiCteStatus callback_status = DearImGuiCteStatus_Ok;
    const auto filter = [callback, userdata, &callback_status](std::string_view input) {
        if (callback_status != DearImGuiCteStatus_Ok) {
            return std::string(input);
        }
        const char* output = nullptr;
        size_t output_len = 0;
        callback_status = callback(
            userdata,
            input.data(),
            input.size(),
            &output,
            &output_len);
        if (callback_status != DearImGuiCteStatus_Ok) {
            return std::string(input);
        }
        if (!valid_bytes(output, output_len)) {
            callback_status = DearImGuiCteStatus_InvalidValue;
            return std::string(input);
        }
        return output_len == 0 ? std::string() : std::string(output, output_len);
    };
    if (lines) {
        editor->FilterLines(filter);
    } else {
        editor->FilterSelections(filter);
    }
    return callback_status;
}

} // namespace

DearImGuiCteStatus dear_imgui_cte_filter_selections(
    TextEditor* editor,
    DearImGuiCteFilterCallback callback,
    void* userdata) noexcept CTE_TRY {
    return filter_text(editor, callback, userdata, false);
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_filter_lines(
    TextEditor* editor,
    DearImGuiCteFilterCallback callback,
    void* userdata) noexcept CTE_TRY {
    return filter_text(editor, callback, userdata, true);
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_clear_callbacks(TextEditor* editor) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    editor->SetChangeCallback(nullptr);
    editor->SetTransactionCallback(nullptr);
    editor->SetInsertor(nullptr);
    editor->SetDeletor(nullptr);
    editor->ClearLineDecorator();
    editor->ClearCustomCaretRenderer();
    editor->ClearCustomLineNumberRenderer();
    editor->ClearLineNumberContextMenuCallback();
    editor->ClearTextContextMenuCallback();
    editor->ClearTextHoverCallback();
    editor->SetLanguageChangedCallback(nullptr);
    editor->SetCustomFunctionCallback(nullptr);
    editor->SetAutoCompleteConfig(nullptr);
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteAutocompleteConfig* dear_imgui_cte_autocomplete_config_create(void) noexcept CTE_TRY {
    return new (std::nothrow) DearImGuiCteAutocompleteConfig{};
} CTE_CATCH(return nullptr;)

void dear_imgui_cte_autocomplete_config_destroy(
    DearImGuiCteAutocompleteConfig* config) noexcept CTE_TRY {
    delete config;
} CTE_CATCH()

DearImGuiCteStatus dear_imgui_cte_autocomplete_config_set_triggers(
    DearImGuiCteAutocompleteConfig* config,
    bool on_typing,
    bool on_shortcut,
    bool in_comments,
    bool in_strings) noexcept CTE_TRY {
    if (config == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    config->value.triggerOnTyping = on_typing;
    config->value.triggerOnShortcut = on_shortcut;
    config->value.triggerInComments = in_comments;
    config->value.triggerInStrings = in_strings;
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_config_set_auto_insert_single(
    DearImGuiCteAutocompleteConfig* config,
    bool enabled) noexcept CTE_TRY {
    if (config == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    config->value.autoInsertSingleSuggestions = enabled;
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_config_set_characters(
    DearImGuiCteAutocompleteConfig* config,
    const char* trigger_codepoints,
    const char* extra_word_codepoints) noexcept CTE_TRY {
    if (config == nullptr || trigger_codepoints == nullptr || extra_word_codepoints == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    AutoCompleteConfig_SetTriggerCodePoints(&config->value, trigger_codepoints);
    AutoCompleteConfig_SetExtraWordCodePoints(&config->value, extra_word_codepoints);
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_config_set_trigger_delay(
    DearImGuiCteAutocompleteConfig* config,
    uint64_t delay_ms) noexcept CTE_TRY {
    if (config == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    using Milliseconds = std::chrono::milliseconds;
    if (delay_ms > static_cast<uint64_t>(std::numeric_limits<Milliseconds::rep>::max())) {
        return DearImGuiCteStatus_InvalidValue;
    }
    config->value.triggerDelay = Milliseconds(static_cast<Milliseconds::rep>(delay_ms));
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_config_set_no_suggestions_label(
    DearImGuiCteAutocompleteConfig* config,
    const char* label,
    size_t label_len) noexcept CTE_TRY {
    if (config == nullptr || !valid_bytes(label, label_len)) {
        return DearImGuiCteStatus_NullArgument;
    }
    config->value.noSuggestionsLabel.assign(label_len == 0 ? "" : label, label_len);
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_config_set_suggestion_width(
    DearImGuiCteAutocompleteConfig* config,
    size_t width) noexcept CTE_TRY {
    if (config == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    config->value.suggestionWidth = width;
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_config_set_callback(
    DearImGuiCteAutocompleteConfig* config,
    DearImGuiCteAutocompleteCallback callback,
    void* callback_userdata) noexcept CTE_TRY {
    if (config == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    config->callback = callback;
    config->callback_userdata = callback == nullptr ? nullptr : callback_userdata;
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_text_editor_set_autocomplete_config(
    TextEditor* editor,
    const DearImGuiCteAutocompleteConfig* config) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (config == nullptr || config->callback == nullptr) {
        editor->SetAutoCompleteConfig(config == nullptr ? nullptr : &config->value);
    } else {
        auto armed = std::make_shared<bool>(false);
        auto value = config->value;
        value.callback = [armed, callback = config->callback, userdata = config->callback_userdata](
                             TextEditor::AutoCompleteState& state) {
            if (*armed) {
                callback(userdata, &state);
            }
        };
        editor->SetAutoCompleteConfig(&value);
        *armed = true;
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_text_editor_set_autocomplete_suggestions(
    TextEditor* editor,
    const char* const* suggestions,
    const size_t* suggestion_lengths,
    size_t suggestion_count) noexcept CTE_TRY {
    if (editor == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (suggestion_count != 0 && (suggestions == nullptr || suggestion_lengths == nullptr)) {
        return DearImGuiCteStatus_NullArgument;
    }
    std::vector<std::string> owned;
    owned.reserve(suggestion_count);
    for (size_t index = 0; index < suggestion_count; ++index) {
        if (!valid_bytes(suggestions[index], suggestion_lengths[index])) {
            return DearImGuiCteStatus_NullArgument;
        }
        owned.emplace_back(
            suggestion_lengths[index] == 0 ? "" : suggestions[index],
            suggestion_lengths[index]);
    }
    editor->SetAutoCompleteSuggestions(owned);
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_state_get_search_term(
    const DearImGuiCteAutocompleteState* state,
    const char** text,
    size_t* text_len) noexcept CTE_TRY {
    if (state == nullptr || text == nullptr || text_len == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    *text = state->searchTerm.data();
    *text_len = state->searchTerm.size();
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_state_get_range(
    const DearImGuiCteAutocompleteState* state,
    DocPos_c* start,
    DocPos_c* end) noexcept CTE_TRY {
    if (state == nullptr || start == nullptr || end == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    *start = {state->searchTermStart.line, state->searchTermStart.index};
    *end = {state->searchTermEnd.line, state->searchTermEnd.index};
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_state_get_context(
    const DearImGuiCteAutocompleteState* state,
    DearImGuiCteAutocompleteContextView* context) noexcept CTE_TRY {
    if (state == nullptr || context == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    *context = {
        state->inIdentifier,
        state->inNumber,
        state->inComment,
        state->inString,
        state->language,
        state->userData,
    };
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_state_clear_suggestions(
    DearImGuiCteAutocompleteState* state) noexcept CTE_TRY {
    if (state == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    AutoCompleteState_ClearSuggestions(state);
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_state_add_suggestion(
    DearImGuiCteAutocompleteState* state,
    const char* suggestion,
    size_t suggestion_len) noexcept CTE_TRY {
    if (state == nullptr || !valid_bytes(suggestion, suggestion_len)) {
        return DearImGuiCteStatus_NullArgument;
    }
    state->suggestions.emplace_back(
        suggestion_len == 0 ? "" : suggestion,
        suggestion_len);
    if (!state->labels.empty()) {
        CTE_TRY {
            state->labels.push_back(state->suggestions.back());
        } CTE_CATCH(
            state->suggestions.pop_back();
            return DearImGuiCteStatus_CallbackFailed;
        )
    }
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_autocomplete_state_set_promise(
    DearImGuiCteAutocompleteState* state,
    bool promised) noexcept CTE_TRY {
    if (state == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    state->suggestionsPromise = promised;
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

KeyMappings* dear_imgui_cte_key_mappings_create_empty(void) noexcept CTE_TRY {
    return new (std::nothrow) TextEditor::KeyMappings{};
} CTE_CATCH(return nullptr;)

KeyMappings* dear_imgui_cte_key_mappings_create_default(void) noexcept CTE_TRY {
    auto* mappings = new (std::nothrow) TextEditor::KeyMappings{};
    if (mappings == nullptr) {
        return nullptr;
    }
    mappings->setDefaults();
    return mappings;
} CTE_CATCH(return nullptr;)

KeyMappings* dear_imgui_cte_key_mappings_clone_from_editor(
    const TextEditor* editor) noexcept CTE_TRY {
    if (editor == nullptr) {
        return nullptr;
    }
    return new (std::nothrow) TextEditor::KeyMappings(editor->GetKeyMappings());
} CTE_CATCH(return nullptr;)

void dear_imgui_cte_key_mappings_destroy(KeyMappings* mappings) noexcept CTE_TRY {
    delete mappings;
} CTE_CATCH()

DearImGuiCteStatus dear_imgui_cte_key_mappings_reset_defaults(
    KeyMappings* mappings) noexcept CTE_TRY {
    if (mappings == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    *mappings = TextEditor::KeyMappings{};
    mappings->setDefaults();
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_key_mappings_insert(
    KeyMappings* mappings,
    ImGuiKeyChord keychord,
    bool repeat,
    Function function) noexcept CTE_TRY {
    if (mappings == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (!valid_key_chord(keychord)) {
        return DearImGuiCteStatus_InvalidValue;
    }
    mappings->insertMapping(keychord, repeat, function);
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

DearImGuiCteStatus dear_imgui_cte_key_mappings_delete(
    KeyMappings* mappings,
    ImGuiKeyChord keychord) noexcept CTE_TRY {
    if (mappings == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    mappings->deleteMapping(keychord);
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

size_t dear_imgui_cte_key_mappings_count(const KeyMappings* mappings) noexcept CTE_TRY {
    if (mappings == nullptr) {
        return 0;
    }
    return mappings->size();
} CTE_CATCH(return 0;)

DearImGuiCteStatus dear_imgui_cte_key_mappings_get(
    const KeyMappings* mappings,
    size_t index,
    KeyMapping* out_mapping) noexcept CTE_TRY {
    if (mappings == nullptr || out_mapping == nullptr) {
        return DearImGuiCteStatus_NullArgument;
    }
    if (index >= mappings->size()) {
        return DearImGuiCteStatus_InvalidValue;
    }
    *out_mapping = (*mappings)[index];
    return DearImGuiCteStatus_Ok;
} CTE_CATCH_STATUS

#undef CTE_CATCH_STATUS
#undef CTE_CATCH
#undef CTE_TRY
