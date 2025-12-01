use std::fs;
use std::path::Path;

/// Processes a JSON file and returns the name if its status is "broken" or "failed".
pub fn process_json_file(file_path: &Path) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(file_path)?;
    let json: serde_json::Value = serde_json::from_str(&content)?;
    if let Some(status) = json.get("status").and_then(|v| v.as_str())
        && (status == "broken" || status == "failed")
        && let Some(name) = json.get("name").and_then(|v| v.as_str())
    {
        return Ok(Some(name.to_string()));
    }

    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    fn create_temp_json(content: &str, filename: &str) -> std::path::PathBuf {
        let mut path = std::env::temp_dir();
        path.push(filename);
        let mut file = File::create(&path).expect("Failed to create temp file");
        file.write_all(content.as_bytes())
            .expect("Failed to write to temp file");
        path
    }

    #[test]
    fn test_process_json_file_broken() {
        let content = r#"{"status": "broken", "name": "TestA"}"#;
        let path = create_temp_json(content, "test_broken.json");
        let result = process_json_file(&path).unwrap();
        assert_eq!(result, Some("TestA".to_string()));
    }

    #[test]
    fn test_process_json_file_failed() {
        let content = r#"{"status": "failed", "name": "TestB"}"#;
        let path = create_temp_json(content, "test_failed.json");
        let result = process_json_file(&path).unwrap();
        assert_eq!(result, Some("TestB".to_string()));
    }

    #[test]
    fn test_process_json_file_passed() {
        let content = r#"{"status": "passed", "name": "TestC"}"#;
        let path = create_temp_json(content, "test_passed.json");
        let result = process_json_file(&path).unwrap();
        assert_eq!(result, None);
    }

    #[test]
    fn test_process_json_file_missing_name() {
        let content = r#"{"status": "broken"}"#;
        let path = create_temp_json(content, "test_missing_name.json");
        let result = process_json_file(&path).unwrap();
        assert_eq!(result, None);
    }

    #[test]
    fn test_process_json_file_invalid_json() {
        let content = r#"{"status": "broken", "name": "TestD""#; // Missing closing }
        let path = create_temp_json(content, "test_invalid.json");
        let result = process_json_file(&path);
        assert!(result.is_err());
    }
}
