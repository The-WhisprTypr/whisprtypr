use crate::{
    database::VocabularyEntry,
    post_process::{PostProcessor, ProcessOptions, VocabularyEntry as PostProcessVocabularyEntry},
    CommandError, CommandResult, DbState,
};
use tauri::State;

/// `language` is set for text that is not a live dictation in the dictation language: transcribed
/// files and translations. Those get plain formatting only, never key commands or code.
#[tauri::command]
pub fn post_process_text(
    db: State<DbState>,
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
    let processor = PostProcessor::with_vocabulary(&entries);
    let live = language.is_none();
    let options = ProcessOptions {
        key_commands: live && settings.voice_commands_enabled,
        code: live && settings.code_dictation_enabled,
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

#[tauri::command]
pub fn extract_voice_commands(db: State<DbState>, text: String) -> CommandResult<String> {
    let sanitized =
        crate::utils::sanitize_text(&text, 100_000).map_err(crate::CommandError::PostProcessing)?;

    if sanitized.is_empty() {
        return Ok(String::new());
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
