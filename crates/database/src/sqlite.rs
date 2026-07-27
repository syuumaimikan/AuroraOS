use rusqlite::Connection;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &str) -> Self {
        let conn = Connection::open(path).unwrap();

        Self { conn }
    }
}
