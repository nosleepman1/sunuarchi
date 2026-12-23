/// Extrait proprement le premier objet JSON `{ ... }` depuis une réponse LLM,
/// même si le modèle l'a entouré de balises markdown ```json ... ``` ou de prose.
pub fn extract_json_object(raw: &str) -> &str {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```JSON"))
        .or_else(|| trimmed.strip_prefix("```"))
        .map(|s| s.trim())
        .and_then(|s| s.strip_suffix("```"))
        .map(|s| s.trim())
        .unwrap_or(trimmed);

    if let (Some(start), Some(end)) = (stripped.find('{'), stripped.rfind('}')) {
        if end >= start {
            return &stripped[start..=end];
        }
    }
    stripped
}

/// Nettoie d'éventuelles balises markdown ```sql ... ``` autour d'un script SQL.
pub fn strip_sql_fences(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_start = trimmed
        .strip_prefix("```sql")
        .or_else(|| trimmed.strip_prefix("```SQL"))
        .or_else(|| trimmed.strip_prefix("```"))
        .unwrap_or(trimmed)
        .trim();
    without_start
        .strip_suffix("```")
        .unwrap_or(without_start)
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_json_from_markdown_fence_or_prose() {
        let fenced = "Voici le résultat :\n```json\n{\"in_scope\": true}\n```\nMerci.";
        assert_eq!(extract_json_object(fenced), "{\"in_scope\": true}");
    }

    #[test]
    fn strips_sql_fences_cleanly() {
        let sql = "```sql\nCREATE TABLE test (id INTEGER PRIMARY KEY);\n```";
        assert_eq!(
            strip_sql_fences(sql),
            "CREATE TABLE test (id INTEGER PRIMARY KEY);"
        );
    }
}
