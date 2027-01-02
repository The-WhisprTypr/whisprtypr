use super::Database;
use crate::meeting::{capture::Who, Line};
use rusqlite::{params, OptionalExtension, Result, Row};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Meeting {
    pub id: i64,
    pub title: String,
    pub started_at: String,
    pub duration_ms: i64,
    pub notes: String,
    pub summary: String,
    /// Questions and answers, as the window keeps them (JSON).
    pub questions: String,
}

const COLUMNS: &str = "id, title, strftime('%Y-%m-%dT%H:%M:%SZ', started_at), duration_ms, notes, summary, questions";

fn meeting(row: &Row) -> Result<Meeting> {
    Ok(Meeting {
        id: row.get(0)?,
        title: row.get(1)?,
        started_at: row.get(2)?,
        duration_ms: row.get(3)?,
        notes: row.get(4)?,
        summary: row.get(5)?,
        questions: row.get(6)?,
    })
}

impl Database {
    pub fn create_meeting(&self, title: &str) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute("INSERT INTO meetings (title) VALUES (?1)", params![title])?;
        Ok(conn.last_insert_rowid())
    }

    /// Newest first. `search` looks at titles, notes, minutes and everything that was said.
    pub fn get_meetings(&self, search: &str) -> Result<Vec<Meeting>> {
        let conn = self.conn.lock().unwrap();
        let pattern = format!("%{}%", search.trim().replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
        let mut query = conn.prepare(&format!(
            "SELECT {COLUMNS} FROM meetings
             WHERE title LIKE ?1 ESCAPE '\\' OR notes LIKE ?1 ESCAPE '\\' OR summary LIKE ?1 ESCAPE '\\'
                OR EXISTS (SELECT 1 FROM meeting_lines WHERE meeting_id = meetings.id AND text LIKE ?1 ESCAPE '\\')
             ORDER BY started_at DESC, id DESC LIMIT 500"
        ))?;
        let found = query.query_map(params![pattern], meeting)?.collect();
        found
    }

    pub fn get_meeting(&self, id: i64) -> Result<Option<Meeting>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(&format!("SELECT {COLUMNS} FROM meetings WHERE id = ?1"), params![id], meeting).optional()
    }

    pub fn get_meeting_lines(&self, id: i64) -> Result<Vec<Line>> {
        let conn = self.conn.lock().unwrap();
        let mut query = conn.prepare("SELECT id, who, start_ms, end_ms, text FROM meeting_lines WHERE meeting_id = ?1 ORDER BY start_ms, id")?;
        let lines = query
            .query_map(params![id], |row| {
                let who: String = row.get(1)?;
                Ok(Line {
                    id: row.get(0)?,
                    who: if who == "you" { Who::You } else { Who::Others },
                    start_ms: row.get(2)?,
                    end_ms: row.get(3)?,
                    text: row.get(4)?,
                })
            })?
            .collect();
        lines
    }

    /// Also makes the meeting as long as its last line, so that nothing is lost if the app ends.
    pub fn add_meeting_line(&self, meeting: i64, line: &Line) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO meeting_lines (meeting_id, who, start_ms, end_ms, text) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![meeting, line.who.name(), line.start_ms, line.end_ms, line.text],
        )?;
        let id = conn.last_insert_rowid();
        conn.execute("UPDATE meetings SET duration_ms = MAX(duration_ms, ?2) WHERE id = ?1", params![meeting, line.end_ms])?;
        Ok(id)
    }

    pub fn delete_meeting_line(&self, id: i64) -> Result<()> {
        self.conn.lock().unwrap().execute("DELETE FROM meeting_lines WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn set_meeting_length(&self, id: i64, duration_ms: i64) -> Result<()> {
        self.conn.lock().unwrap().execute("UPDATE meetings SET duration_ms = ?2 WHERE id = ?1", params![id, duration_ms])?;
        Ok(())
    }

    /// Changes what is given and leaves the rest.
    pub fn update_meeting(&self, id: i64, title: Option<&str>, notes: Option<&str>, summary: Option<&str>, questions: Option<&str>) -> Result<()> {
        self.conn.lock().unwrap().execute(
            "UPDATE meetings SET title = COALESCE(?2, title), notes = COALESCE(?3, notes), summary = COALESCE(?4, summary), questions = COALESCE(?5, questions)
             WHERE id = ?1",
            params![id, title, notes, summary, questions],
        )?;
        Ok(())
    }

    pub fn delete_meeting(&self, id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM meeting_lines WHERE meeting_id = ?1", params![id])?;
        conn.execute("DELETE FROM meetings WHERE id = ?1", params![id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_meeting_is_kept_found_and_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::new(dir.path().to_path_buf()).unwrap();
        let id = db.create_meeting("Monday").unwrap();
        db.create_meeting("Other").unwrap();
        let line = |who, start_ms, text: &str| Line { id: 0, who, start_ms, end_ms: start_ms + 500, text: text.to_string() };
        db.add_meeting_line(id, &line(Who::Others, 3000, "The budget is 50% higher")).unwrap();
        let echo = db.add_meeting_line(id, &line(Who::You, 1000, "Hello")).unwrap();
        assert_eq!(db.get_meeting_lines(id).unwrap().iter().map(|l| l.start_ms).collect::<Vec<_>>(), [1000, 3000], "in the order they were said");
        db.delete_meeting_line(echo).unwrap();

        db.update_meeting(id, None, Some("ask about costs"), None, None).unwrap();
        db.update_meeting(id, Some("Budget"), None, None, None).unwrap();
        let found = db.get_meetings("50%").unwrap();
        assert_eq!((found.len(), found[0].title.as_str(), found[0].notes.as_str(), found[0].duration_ms), (1, "Budget", "ask about costs", 3500));
        assert_eq!(db.get_meetings("").unwrap().len(), 2);

        db.delete_meeting(id).unwrap();
        assert!(db.get_meeting(id).unwrap().is_none() && db.get_meeting_lines(id).unwrap().is_empty());
        db.factory_reset().unwrap();
        assert!(db.get_meetings("").unwrap().is_empty());
    }
}
