use crate::{
    database::VocabularyEntry,
    post_process::{snippets, PostProcessor, ProcessOptions, VocabularyEntry as PostProcessVocabularyEntry},
    CommandError, CommandResult, DbState, LicenseManagerState,
};
use tauri::State;

/// `language` is set for text that is not a live dictation in the dictation language: transcribed
/// files and translations. Those get plain formatting only, never key commands or code.
#[tauri::command]
pub fn post_process_text(
    db: State<DbState>,
    license_manager: State<LicenseManagerState>,
    text: String,
    language: Option<String>,
) -> CommandResult<String> {
    let sanitized =
        crate::utils::sanitize_text(&text, 100_000).map_err(crate::CommandError::PostProcessing)?;

    if sanitized.is_empty() {
        return Ok(String::new());
    }

    let settings = db.0.get_settings().map_err(CommandError::Database)?;
    let entries: Vec<PostProcessVocabularyEntry> = settings
        .custom_vocabulary
        .into_iter()
        .map(|e: VocabularyEntry| PostProcessVocabularyEntry::new(e.spoken, e.written))
        .collect();
    let live = language.is_none();
    let spoken = language.as_deref().unwrap_or(&settings.language);
    // A recording of somebody else is written down as it was said.
    let processor = PostProcessor::with_vocabulary(&entries)
        .spoken_punctuation((live && settings.spoken_punctuation_enabled).then_some(spoken))
        .without_fillers((live && settings.remove_fillers_enabled).then_some(spoken));
    // Voice commands and code dictation are part of Pro. Without it the words are typed as said.
    let extras = live
        && (settings.voice_commands_enabled || settings.code_dictation_enabled)
        && crate::has_pro(&db.0, &license_manager.0);
    let options = ProcessOptions {
        key_commands: extras && settings.voice_commands_enabled,
        code: extras && settings.code_dictation_enabled,
    };
    let processed = processor.process_with(&sanitized, options);

    // Harper only knows English prose, so leave code and other languages alone.
    let final_text = if settings.grammar_check_enabled && !options.code {
        let dialect = settings
            .grammar_check_dialect
            .parse::<crate::GrammarDialect>()
            .unwrap_or_default();
        let keep: Vec<&str> = entries.iter().map(|e| e.written.as_str()).collect();
        crate::grammar::fix_dictation(&processed, language.as_deref().unwrap_or(&settings.language), dialect, &keep)
    } else {
        processed
    };

    Ok(final_text)
}

/// Cut a dictation where the user asked for one of their saved texts.
#[tauri::command]
pub fn split_snippets(db: State<DbState>, text: String) -> CommandResult<Vec<snippets::Part>> {
    let sanitized =
        crate::utils::sanitize_text(&text, 100_000).map_err(crate::CommandError::PostProcessing)?;
    let settings = db.0.get_settings().map_err(CommandError::Database)?;
    Ok(snippets::split(&sanitized, &settings.snippets))
}

/// The AI formatting style for the application the user is writing in, or null for the usual one.
// Not async: macOS answers on the main thread only.
#[tauri::command]
pub fn style_for_active_app(db: State<DbState>) -> CommandResult<Option<String>> {
    let settings = db.0.get_settings().map_err(CommandError::Database)?;
    if !settings.app_styles.enabled {
        return Ok(None);
    }
    Ok(crate::active_app::focused().and_then(|app| settings.app_styles.style_for(&app).map(str::to_string)))
}

#[tauri::command]
pub fn extract_voice_commands(
    db: State<DbState>,
    license_manager: State<LicenseManagerState>,
    text: String,
) -> CommandResult<String> {
    let sanitized =
        crate::utils::sanitize_text(&text, 100_000).map_err(crate::CommandError::PostProcessing)?;

    if sanitized.is_empty() {
        return Ok(String::new());
    }
    if !crate::has_pro(&db.0, &license_manager.0) {
        return Ok(sanitized);
    }

    let processor = build_processor(&db)?;
    let processed = processor.extract_voice_commands(&sanitized);

    Ok(processed)
}

fn build_processor(db: &State<DbState>) -> CommandResult<PostProcessor> {
    let settings = db.0.get_settings().map_err(CommandError::Database)?;
    let entries: Vec<PostProcessVocabularyEntry> = settings
        .custom_vocabulary
        .into_iter()
        .map(|e: VocabularyEntry| PostProcessVocabularyEntry::new(e.spoken, e.written))
        .collect();
    Ok(PostProcessor::with_vocabulary(&entries))
}
