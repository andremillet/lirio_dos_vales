use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Patient {
    pub cpf: String,
    pub nome: String,
    pub data_nascimento: String,
    pub dados_clinicos: Option<serde_json::Value>,
}

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS patients (
            cpf TEXT PRIMARY KEY,
            nome TEXT NOT NULL,
            data_nascimento TEXT NOT NULL,
            dados_clinicos TEXT
        )",
        [],
    )?;
    Ok(())
}

pub fn import_csv(conn: &Connection, csv_path: &str) -> Result<()> {
    let mut rdr = csv::Reader::from_path(csv_path)?;
    let mut stmt = conn.prepare(
        "INSERT OR IGNORE INTO patients (cpf, nome, data_nascimento, dados_clinicos) VALUES (?, ?, ?, ?)"
    )?;
    for result in rdr.records() {
        let record = result?;
        let cpf = record.get(2).unwrap().to_string();
        let nome = record.get(0).unwrap().to_string();
        let data_nascimento = record.get(1).unwrap().to_string();
        // Validate CPF and date here if needed
        stmt.execute([cpf, nome, data_nascimento, "{}".to_string()])?;
    }
    Ok(())
}

pub fn list_patients(conn: &Connection, page: usize, per_page: usize) -> Result<Vec<Patient>> {
    let offset = (page - 1) * per_page;
    let mut stmt = conn.prepare(
        "SELECT cpf, nome, data_nascimento, dados_clinicos FROM patients ORDER BY nome ASC LIMIT ? OFFSET ?"
    )?;
    let patient_iter = stmt.query_map([per_page as i64, offset as i64], |row| {
        Ok(Patient {
            cpf: row.get(0)?,
            nome: row.get(1)?,
            data_nascimento: row.get(2)?,
            dados_clinicos: row.get::<_, Option<String>>(3)?.and_then(|s| serde_json::from_str(&s).ok()),
        })
    })?;
    let mut patients = Vec::new();
    for patient in patient_iter {
        patients.push(patient?);
    }
    Ok(patients)
}

pub fn get_patient(conn: &Connection, cpf: &str) -> Result<Patient> {
    let mut stmt = conn.prepare(
        "SELECT cpf, nome, data_nascimento, dados_clinicos FROM patients WHERE cpf = ?"
    )?;
    let patient = stmt.query_row([cpf], |row| {
        Ok(Patient {
            cpf: row.get(0)?,
            nome: row.get(1)?,
            data_nascimento: row.get(2)?,
            dados_clinicos: row.get::<_, Option<String>>(3)?.and_then(|s| serde_json::from_str(&s).ok()),
        })
    })?;
    Ok(patient)
}

pub fn search_patients(conn: &Connection, query: &str) -> Result<Vec<Patient>> {
    let sql = "SELECT cpf, nome, data_nascimento, dados_clinicos FROM patients WHERE nome LIKE ? OR cpf LIKE ? ORDER BY nome ASC LIMIT 10";
    let mut stmt = conn.prepare(sql)?;
    let like_query = format!("%{}%", query);
    let patient_iter = stmt.query_map([like_query.clone(), like_query], |row| {
        Ok(Patient {
            cpf: row.get(0)?,
            nome: row.get(1)?,
            data_nascimento: row.get(2)?,
            dados_clinicos: row.get::<_, Option<String>>(3)?.and_then(|s| serde_json::from_str(&s).ok()),
        })
    })?;
    let mut patients = Vec::new();
    for patient in patient_iter {
        patients.push(patient?);
    }
    Ok(patients)
}