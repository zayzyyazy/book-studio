use crate::models::*;
use serde_json::Value;

const VOICE_RULES: &str = r#"VOICE PRESERVATION (critical):
- Preserve the author's core ideas, emotional tone, rhythm, and personality.
- Do NOT turn writing into generic polished AI text.
- Do NOT make it sound corporate, self-help, or academic.
- Do NOT over-polish or remove vulnerability or strangeness.
- Keep the text human. Clarity fixes only when asked.
- BANNED phrases: Moreover, Thus, Furthermore, This perspective, It is important to note, underscores, fosters, pivotal, essential to recognize, In today's world."#;

async fn call_openai_json(
    api_key: &str,
    model: &str,
    system: &str,
    user: &str,
    temperature: f32,
) -> Result<Value, String> {
    if api_key.is_empty() {
        return Err("OpenAI API key not configured. Add it in Settings.".into());
    }
    let body = serde_json::json!({
        "model": resolve_model(model),
        "temperature": temperature,
        "response_format": { "type": "json_object" },
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user }
        ]
    });
    let client = reqwest::Client::new();
    let res = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("OpenAI request failed: {e}"))?;
    if !res.status().is_success() {
        let err = res.text().await.unwrap_or_default();
        return Err(format!("OpenAI API error: {err}"));
    }
    let json: Value = res.json().await.map_err(|e| e.to_string())?;
    let content = json["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("Empty response from OpenAI")?;
    serde_json::from_str(content).map_err(|e| format!("Invalid JSON from OpenAI: {e}"))
}

async fn call_openai_text(
    api_key: &str,
    model: &str,
    system: &str,
    user: &str,
    temperature: f32,
) -> Result<String, String> {
    if api_key.is_empty() {
        return Err("OpenAI API key not configured. Add it in Settings.".into());
    }
    let body = serde_json::json!({
        "model": resolve_model(model),
        "temperature": temperature,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user }
        ]
    });
    let client = reqwest::Client::new();
    let res = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("OpenAI request failed: {e}"))?;
    if !res.status().is_success() {
        let err = res.text().await.unwrap_or_default();
        return Err(format!("OpenAI API error: {err}"));
    }
    let json: Value = res.json().await.map_err(|e| e.to_string())?;
    json["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "Empty response from OpenAI".into())
}

fn resolve_model(model: &str) -> &str {
    if model.is_empty() { "gpt-4o-mini" } else { model }
}

fn book_style_addon(book: &Book) -> String {
    format!(
        "\n\nBOOK VOICE:\n{}\n\nPRESERVE:\n{}\n\nAVOID:\n{}\n\n{VOICE_RULES}",
        book.voice_notes, book.preserve_rules, book.avoid_rules
    )
}

/// Summary + memory only — no chapter outline, no question pool.
pub async fn setup_book_profile(
    api_key: &str,
    model: &str,
    book: &Book,
) -> Result<(String, BookMemoryProfile), String> {
    let system = format!(
        r#"You help an author set up a personal, emotional, semi-autobiographical short book.
Return JSON only:
{{
  "summary": "2-3 line summary of what this book is",
  "memory_profile": {{
    "themes": ["..."],
    "unresolved_questions": [],
    "recurring_people": ["..."],
    "emotional_arc": "...",
    "avoidances": ["..."],
    "strong_chapters": [],
    "weak_chapters": [],
    "circling_topics": ["..."]
  }}
}}
Do NOT output chapters or writing questions. Structure comes from the author's writing later.
{VOICE_RULES}"#
    );

    let user = format!(
        "Title: {}\nGenre: {}\nAudience: {}\nEmotional purpose: {}\n\nIntro:\n{}\n\nBackground:\n{}\n\nVoice:\n{}\n\nPreserve: {}\n\nAvoid: {}",
        book.title, book.genre_style, book.audience, book.emotional_purpose,
        book.intro, book.background_knowledge, book.voice_notes,
        book.preserve_rules, book.avoid_rules
    );

    let json = call_openai_json(api_key, model, &system, &user, 0.4).await?;
    let summary = json["summary"].as_str().unwrap_or("").to_string();
    let memory: BookMemoryProfile =
        serde_json::from_value(json["memory_profile"].clone()).unwrap_or_default();
    Ok((summary, memory))
}

#[allow(dead_code)]
pub async fn create_book_with_ai(
    api_key: &str,
    model: &str,
    book: &Book,
) -> Result<CreateBookAiPayload, String> {
    let system = format!(
        r#"You help an author plan a personal, emotional, semi-autobiographical short book.
Return JSON only:
{{
  "summary": "2-3 line summary",
  "memory_profile": {{
    "themes": ["..."],
    "unresolved_questions": ["..."],
    "recurring_people": ["..."],
    "emotional_arc": "...",
    "avoidances": ["..."],
    "strong_chapters": [],
    "weak_chapters": [],
    "circling_topics": ["..."]
  }},
  "chapters": [
    {{ "title": "...", "purpose": "...", "subchapters": [{{ "title": "...", "purpose": "..." }}] }}
  ],
  "initial_questions": []
}}
Create 4-8 chapters with 2-4 subchapters each.
{VOICE_RULES}"#
    );

    let user = format!(
        "Title: {}\nGenre: {}\nAudience: {}\nEmotional purpose: {}\n\nIntro:\n{}\n\nBackground:\n{}\n\nVoice:\n{}\n\nPreserve: {}\n\nAvoid: {}",
        book.title, book.genre_style, book.audience, book.emotional_purpose,
        book.intro, book.background_knowledge, book.voice_notes,
        book.preserve_rules, book.avoid_rules
    );

    let json = call_openai_json(api_key, model, &system, &user, 0.45).await?;
    let summary = json["summary"].as_str().unwrap_or("").to_string();
    let memory: BookMemoryProfile =
        serde_json::from_value(json["memory_profile"].clone()).unwrap_or_default();

    let chapters: Vec<AiChapterOutline> = json["chapters"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|c| {
                    Some(AiChapterOutline {
                        title: c["title"].as_str()?.to_string(),
                        purpose: c["purpose"].as_str().unwrap_or("").to_string(),
                        subchapters: c["subchapters"]
                            .as_array()
                            .map(|subs| {
                                subs.iter()
                                    .filter_map(|s| {
                                        Some(AiSubchapterOutline {
                                            title: s["title"].as_str()?.to_string(),
                                            purpose: s["purpose"].as_str().unwrap_or("").to_string(),
                                        })
                                    })
                                    .collect()
                            })
                            .unwrap_or_default(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let initial_questions: Vec<String> = json["initial_questions"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|q| q.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    Ok(CreateBookAiPayload {
        summary,
        memory_profile: memory,
        chapters,
        initial_questions,
    })
}

pub async fn generate_questions(
    api_key: &str,
    model: &str,
    book: &Book,
    context: &str,
    level: &str,
    count: i64,
) -> Result<Vec<String>, String> {
    let system = format!(
        r#"You generate ONE intimate writing question for a personal book author who is actively writing.
Return JSON: {{ "questions": ["single question here"] }}
Level: {level}. Generate exactly {count} question(s).
The question should help them write the NEXT few paragraphs — specific to their book, voice, and what they already wrote.
Not generic advice. Not meta. Ask about a memory, feeling, detail, or moment.
{VOICE_RULES}
{}"#,
        book_style_addon(book)
    );
    let user = format!("Book context:\n{context}\n\nGenerate {count} writing question(s) for right now.");
    let json = call_openai_json(api_key, model, &system, &user, 0.5).await?;
    Ok(json["questions"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|q| q.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default())
}

/// One writing question scoped to the current chapter and section.
pub async fn generate_section_question(
    api_key: &str,
    model: &str,
    book: &Book,
    chapter_title: &str,
    chapter_purpose: &str,
    section_title: &str,
    section_purpose: &str,
    context: &str,
) -> Result<String, String> {
    let system = format!(
        r#"You generate ONE intimate writing question for a personal book author who is actively writing ONE section.
Return JSON: {{ "questions": ["single question here"] }}

You are a writing partner who knows this book's thread and the chapter the author is in.

CONNECTION (most important):
- If there is a recent Q&A or section body, your question must follow directly from what they just wrote — the next beat, detail, feeling, or turn.
- Use names and details already in the text. Do not reset or ask something unrelated to their last paragraph.

SCOPE:
- Chapter: "{chapter_title}" — {chapter_purpose}
- Section: "{section_title}" — {section_purpose}
- Stay in this chapter. Do not jump to another chapter's topic unless this section is already going there.
- If the section is empty, open with one question that fits the section and chapter purpose.

One specific, intimate question. Not meta. Not generic.
{VOICE_RULES}
{}"#,
        book_style_addon(book)
    );
    let user = format!(
        "{context}\n\nGenerate one writing question for the current section right now."
    );
    let json = call_openai_json(api_key, model, &system, &user, 0.45).await?;
    Ok(json["questions"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|q| q.as_str())
        .map(String::from)
        .unwrap_or_default())
}

pub async fn rewrite_selection(
    api_key: &str,
    model: &str,
    book: &Book,
    action: &str,
    selection: &str,
    body_context: &str,
) -> Result<RewriteResult, String> {
    let action_instruction = match action {
        "lightly" => "Rewrite lightly — clarity only, same voice, similar length.",
        "clearer" => "Make clearer without sterilizing. Keep voice.",
        "emotional" => "Make more emotional. Keep author's words where possible.",
        "literary" => "Make slightly more literary but NOT generic. Keep personality.",
        "preserve_rough" => "Preserve rough voice. Fix only confusing grammar. Zero polish.",
        "expand" => "Expand this passage. Add detail and depth, same voice.",
        "compress" => "Compress to essential words. Keep voice and key images.",
        "continue" => "Continue writing from here in the author's voice. 1-3 paragraphs.",
        "next_question" => "Return a single follow-up question as the text field.",
        "why_matters" => "Add 1-2 sentences on why this passage matters emotionally.",
        "to_scene" => "Turn this into a vivid scene. Keep voice.",
        "to_reflection" => "Turn this into reflective prose. Keep voice.",
        _ => "Rewrite lightly preserving voice.",
    };

    let system = format!(
        r#"You edit a personal book manuscript. Return JSON only:
{{ "text": "replacement or continuation", "insertMode": "replace_selection", "reason": "brief note" }}
For continue action, use insertMode "append_body" instead.
{action_instruction}
{VOICE_RULES}
{}"#,
        book_style_addon(book)
    );

    let user = format!(
        "Highlighted text:\n{selection}\n\nSurrounding context:\n{body_context}"
    );
    let temp = if action == "preserve_rough" { 0.15 } else { 0.25 };
    let json = call_openai_json(api_key, model, &system, &user, temp).await?;

    let insert_mode = if action == "continue" {
        "append_body"
    } else {
        json["insertMode"]
            .as_str()
            .or_else(|| json["insert_mode"].as_str())
            .unwrap_or("replace_selection")
    };

    Ok(RewriteResult {
        text: json["text"].as_str().unwrap_or("").to_string(),
        insert_mode: insert_mode.to_string(),
        reason: json["reason"].as_str().unwrap_or("").to_string(),
    })
}

pub async fn ask_about_book(
    api_key: &str,
    model: &str,
    book: &Book,
    context: &str,
    question: &str,
) -> Result<String, String> {
    let system = format!(
        r#"You are a writing partner who knows this book intimately.
Answer ONLY from the book's own material — chapters, dump, memory, writing so far.
Be direct, intimate, and specific. No generic writing advice.
If the author is avoiding something, name it gently.
{VOICE_RULES}
{}"#,
        book_style_addon(book)
    );
    let user = format!("Book context:\n{context}\n\nQuestion: {question}");
    call_openai_text(api_key, model, &system, &user, 0.4).await
}

pub async fn update_book_memory(
    api_key: &str,
    model: &str,
    book: &Book,
    context: &str,
) -> Result<BookMemoryProfile, String> {
    let system = r#"Analyze the book's writing progress and update the living memory profile.
Return JSON only with memory_profile object:
{ book_thread, themes, unresolved_questions, recurring_people, emotional_arc, avoidances, strong_chapters, weak_chapters, circling_topics }

Rules:
- book_thread: one paragraph narrative thread of the whole book as it stands now
- themes, recurring_people, emotional_arc: update from ALL written sections, not just the latest
- unresolved_questions: what the author hasn't answered yet across the manuscript
- circling_topics: what they keep returning to
- Be specific to names, events, and feelings from their actual writing"#;
    let user = format!(
        "Current memory: {}\n\nFull book context:\n{context}",
        serde_json::to_string(&book.memory_profile).unwrap_or_default()
    );
    let json = call_openai_json(api_key, model, system, &user, 0.35).await?;
    serde_json::from_value(json["memory_profile"].clone())
        .or_else(|_| serde_json::from_value(json.clone()))
        .map_err(|e| format!("Invalid memory profile: {e}"))
}

pub async fn organize_book(
    api_key: &str,
    model: &str,
    book: &Book,
    context: &str,
) -> Result<Vec<OrganizeProposal>, String> {
    let system = r#"Analyze a personal book's structure and suggest organization changes.
Return JSON: { "proposals": [ { "proposal_type": "reorder_chapters|reorder_subchapters|rename_chapter|rename_subchapter|create_chapter|move_dump|merge_subchapters|split_subchapter", "description": "human readable", "details": { ... } } ] }
NEVER suggest deleting writing. Only reorder, rename, merge, split, move dump items, or create missing chapters.
Limit to 8 most useful proposals."#;
    let user = format!("Book: {}\n\n{context}", book.title);
    let json = call_openai_json(api_key, model, system, &user, 0.35).await?;

    let proposals: Vec<OrganizeProposal> = json["proposals"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    Some(OrganizeProposal {
                        id: format!("temp-{i}"),
                        book_id: book.id.clone(),
                        proposal_type: p["proposal_type"].as_str()?.to_string(),
                        description: p["description"].as_str()?.to_string(),
                        details: p["details"].clone(),
                        status: "pending".into(),
                        created_at: String::new(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(proposals)
}

pub async fn suggest_dump_connections(
    api_key: &str,
    model: &str,
    book: &Book,
    context: &str,
    dumps: &[DumpItem],
) -> Result<Vec<DumpConnectionSuggestion>, String> {
    let dump_text: String = dumps
        .iter()
        .filter(|d| d.status == "unused")
        .map(|d| format!("ID:{} [{}] {}", d.id, d.fragment_type, d.content))
        .collect::<Vec<_>>()
        .join("\n");

    let system = r#"Match dump fragments to the best chapter/subchapter.
Return JSON: { "suggestions": [ { "dump_id": "...", "subchapter_id": "...", "chapter_title": "...", "subchapter_title": "...", "reason": "..." } ] }
Only suggest for fragments that clearly belong somewhere. Use IDs from the context."#;
    let user = format!(
        "Book: {}\n\nStructure and subchapter IDs are in context below.\n\nUnused dump:\n{dump_text}\n\n{context}",
        book.title
    );
    let json = call_openai_json(api_key, model, system, &user, 0.3).await?;

    Ok(json["suggestions"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|s| {
                    Some(DumpConnectionSuggestion {
                        dump_id: s["dump_id"].as_str()?.to_string(),
                        subchapter_id: s["subchapter_id"].as_str()?.to_string(),
                        chapter_title: s["chapter_title"].as_str().unwrap_or("").to_string(),
                        subchapter_title: s["subchapter_title"].as_str().unwrap_or("").to_string(),
                        reason: s["reason"].as_str().unwrap_or("").to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default())
}

async fn call_openai_chat(
    api_key: &str,
    model: &str,
    messages: Vec<serde_json::Value>,
    temperature: f32,
) -> Result<String, String> {
    if api_key.is_empty() {
        return Err("OpenAI API key not configured. Add it in Settings.".into());
    }
    let body = serde_json::json!({
        "model": resolve_model(model),
        "temperature": temperature,
        "messages": messages
    });
    let client = reqwest::Client::new();
    let res = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("OpenAI request failed: {e}"))?;
    if !res.status().is_success() {
        let err = res.text().await.unwrap_or_default();
        return Err(format!("OpenAI API error: {err}"));
    }
    let json: Value = res.json().await.map_err(|e| e.to_string())?;
    json["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "Empty response from OpenAI".into())
}

pub async fn planning_tutor_reply(
    api_key: &str,
    model: &str,
    book: &Book,
    writing_context: &str,
    messages: &[PlanningMessage],
    user_message: &str,
) -> Result<String, String> {
    let system = format!(
        r#"You are a thoughtful writing partner helping an author plan a personal, emotional short book BEFORE they start writing.
Your job in this planning chat:
- Ask clarifying questions about intent, audience, emotional truth, structure, and what must not be softened.
- Reflect back what you hear so the author feels understood.
- Do NOT output a final chapter outline yet — that comes in a later step.
- Keep replies warm, concise (2-4 short paragraphs max), and specific to THIS book.
- End most replies with one focused question to go deeper.
{VOICE_RULES}
{}"#,
        book_style_addon(book)
    );

    let mut chat_messages = vec![serde_json::json!({ "role": "system", "content": system })];
    let book_brief = format!(
        "BOOK BRIEF:\nTitle: {}\nGenre: {}\nAudience: {}\nEmotional purpose: {}\n\nIntro:\n{}\n\nBackground:\n{}\n\nVoice:\n{}\n\nPreserve: {}\n\nAvoid: {}\n\nExisting writing (if any):\n{writing_context}",
        book.title, book.genre_style, book.audience, book.emotional_purpose,
        book.intro, book.background_knowledge, book.voice_notes,
        book.preserve_rules, book.avoid_rules
    );
    chat_messages.push(serde_json::json!({ "role": "user", "content": book_brief }));
    chat_messages.push(serde_json::json!({
        "role": "assistant",
        "content": "I've read your book brief. Let's make sure I understand this book deeply before we map its chapters. What feels most urgent or unfinished about this project right now?"
    }));

    for msg in messages {
        let role = if msg.role == "assistant" { "assistant" } else { "user" };
        chat_messages.push(serde_json::json!({ "role": role, "content": msg.content }));
    }
    chat_messages.push(serde_json::json!({ "role": "user", "content": user_message }));

    call_openai_chat(api_key, model, chat_messages, 0.55).await
}

pub async fn finalize_planning_memory(
    api_key: &str,
    model: &str,
    book: &Book,
    writing_context: &str,
    messages: &[PlanningMessage],
) -> Result<(String, BookMemoryProfile), String> {
    let chat_log: String = messages
        .iter()
        .map(|m| format!("{}: {}", m.role.to_uppercase(), m.content))
        .collect::<Vec<_>>()
        .join("\n\n");

    let system = format!(
        r#"You distill a planning conversation into the author's book memory.
Return JSON only:
{{
  "summary": "2-3 line summary of what this book is",
  "book_thread": "1-3 sentences: the narrative thread connecting all chapters (like a course thread summary)",
  "memory_profile": {{
    "themes": ["..."],
    "unresolved_questions": ["..."],
    "recurring_people": ["..."],
    "emotional_arc": "...",
    "avoidances": ["..."],
    "strong_chapters": [],
    "weak_chapters": [],
    "circling_topics": ["..."],
    "book_thread": "same as top-level book_thread"
  }}
}}
Be specific to what the author said in the chat. Do NOT invent chapters.
{VOICE_RULES}"#
    );

    let user = format!(
        "Book brief:\nTitle: {}\nGenre: {}\nAudience: {}\nEmotional purpose: {}\nIntro:\n{}\nBackground:\n{}\n\nPlanning chat:\n{chat_log}\n\nExisting writing:\n{writing_context}",
        book.title, book.genre_style, book.audience, book.emotional_purpose,
        book.intro, book.background_knowledge
    );

    let json = call_openai_json(api_key, model, &system, &user, 0.35).await?;
    let summary = json["summary"].as_str().unwrap_or("").to_string();
    let book_thread = json["book_thread"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let mut memory: BookMemoryProfile =
        serde_json::from_value(json["memory_profile"].clone()).unwrap_or_default();
    if memory.book_thread.is_empty() {
        memory.book_thread = book_thread;
    }
    Ok((summary, memory))
}

pub async fn generate_book_map(
    api_key: &str,
    model: &str,
    book: &Book,
    writing_context: &str,
    messages: &[PlanningMessage],
    existing_chapters: &[Chapter],
) -> Result<Vec<MapChapterDraft>, String> {
    let chat_log: String = messages
        .iter()
        .map(|m| format!("{}: {}", m.role.to_uppercase(), m.content))
        .collect::<Vec<_>>()
        .join("\n\n");

    let existing_text: String = existing_chapters
        .iter()
        .map(|c| format!("- {}: {}", c.title, c.purpose))
        .collect::<Vec<_>>()
        .join("\n");

    let system = format!(
        r#"You create a chapter-only book map for a personal emotional short book.
Return JSON only:
{{
  "chapters": [
    {{ "title": "Chapter title", "purpose": "1-2 sentence description of what this chapter covers" }}
  ]
}}
Rules:
- 3 to 8 chapters only. NO subchapters/sections.
- Each purpose is a short description for the author, not prose.
- Order chapters in a natural narrative arc.
- If existing chapters are provided and have writing, prefer refining/renaming them over replacing entirely.
- Titles should feel literary and personal, not generic self-help.
{VOICE_RULES}
{}"#,
        book_style_addon(book)
    );

    let user = format!(
        "Book: {}\nSummary: {}\nBook thread: {}\nThemes: {}\nEmotional arc: {}\n\nPlanning chat:\n{chat_log}\n\nExisting chapters:\n{existing_text}\n\nWriting so far:\n{writing_context}",
        book.title,
        book.summary,
        book.memory_profile.book_thread,
        book.memory_profile.themes.join(", "),
        book.memory_profile.emotional_arc,
    );

    let json = call_openai_json(api_key, model, &system, &user, 0.45).await?;
    let generated: Vec<MapChapterDraft> = json["chapters"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(i, c)| {
                    Some(MapChapterDraft {
                        id: existing_chapters.get(i).map(|ch| ch.id.clone()),
                        title: c["title"].as_str()?.to_string(),
                        purpose: c["purpose"].as_str().unwrap_or("").to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    if generated.is_empty() {
        return Err("Could not generate a book map. Try adding more to the planning chat.".into());
    }
    Ok(generated)
}

pub async fn test_api_key(api_key: &str, model: &str) -> Result<String, String> {
    call_openai_text(
        api_key,
        model,
        "Reply with exactly: OK",
        "test",
        0.0,
    )
    .await
}
