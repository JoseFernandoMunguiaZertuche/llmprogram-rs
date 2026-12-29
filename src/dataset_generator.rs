use rusqlite::Connection;
use std::fs::File;
use std::io::{BufWriter, Write};
use anyhow::Result;

/// Generate an instruction dataset for LLM fine-tuning from a SQLite log file.
/// 
/// # Arguments
/// 
/// * `database_path` - The path to the SQLite database file
/// * `output_path` - The path to write the generated dataset to
/// 
/// # Returns
/// 
/// * `Result<()>` - Ok if successful, Err if there was an error
pub fn generate_dataset(database_path: &str, output_path: &str) -> Result<()> {
    if !std::path::Path::new(database_path).exists() {
        anyhow::bail!("database not found: {}", database_path);
    }
    // Open the database
    let conn = Connection::open(database_path)?;
    
    // Query the program logs
    let mut stmt = conn.prepare("SELECT llm_input, llm_output FROM program_logs")?;
    let rows = stmt.query_map([], |row| {
        let llm_input: String = row.get(0)?;
        let llm_output: String = row.get(1)?;
        Ok((llm_input, llm_output))
    })?;
    
    // Create the output file
    let file = File::create(output_path)?;
    let mut writer = BufWriter::new(file);
    
    // Process each row and write to the output file
    for row in rows {
        let (llm_input, llm_output) = row?;
        
        // Create a JSON object with instruction and output
        let dataset_entry = serde_json::json!({
            "instruction": llm_input,
            "output": llm_output
        });
        
        // Write to file as JSONL (JSON Lines format)
        writeln!(writer, "{}", dataset_entry)?;
    }
    
    // Flush the writer to ensure all data is written
    writer.flush()?;
    
    println!("Dataset generated and saved to {}", output_path);
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_database_is_reported_and_not_created() {
        let dir = std::env::temp_dir().join(format!(
            "llmprogram_missing_db_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("missing.db");
        let out = dir.join("out.jsonl");
        let err = generate_dataset(db.to_str().unwrap(), out.to_str().unwrap())
            .unwrap_err()
            .to_string();
        assert!(err.contains("database not found"), "{err}");
        assert!(err.contains("missing.db"), "{err}");
        assert!(!db.exists(), "the missing database must not be created");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
