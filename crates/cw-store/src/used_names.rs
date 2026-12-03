//! What a chat's names tool asks (`tools::names::Storage`): the names it used
//! (`chat_used_names`, a row per name, which goes with its chat) and those of
//! the chat's people.

use cw_coding::tools::names::Storage;
use rusqlite::params;

use crate::Db;
use crate::chat_characters::cast_of;

impl Storage for Db {
    fn used_names(&self, chat_id: i64) -> anyhow::Result<(Vec<String>, Vec<String>)> {
        let rows: Vec<(bool, String)> = self.with(|conn| {
            let mut query =
                conn.prepare("select last, name from chat_used_names where chat_id = ?1")?;
            query
                .query_map([chat_id], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect()
        })?;
        let (last, first): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(last, _)| *last);
        let names = |rows: Vec<(bool, String)>| rows.into_iter().map(|(_, name)| name).collect();
        Ok((names(first), names(last)))
    }

    fn keep_used_names(
        &self,
        chat_id: i64,
        first: &[String],
        last: &[String],
    ) -> anyhow::Result<()> {
        Ok(self.with(|conn| {
            let done = conn.transaction()?;
            done.execute("delete from chat_used_names where chat_id = ?1", [chat_id])?;
            {
                let mut add = done.prepare(
                    "insert or ignore into chat_used_names (chat_id, last, name) values (?1, ?2, ?3)",
                )?;
                for (names, is_last) in [(first, false), (last, true)] {
                    for name in names {
                        add.execute(params![chat_id, is_last, name])?;
                    }
                }
            }
            done.commit()
        })?)
    }

    fn people_names(&self, chat_id: i64) -> anyhow::Result<Vec<String>> {
        Ok(self.with(|conn| {
            let cast = cast_of(conn, chat_id)?;
            let mut names: Vec<String> = cast.into_iter().map(|(_, name)| name).collect();
            let mut persona = conn.prepare_cached(
                "select p.name from chats c join personas p on p.id = c.persona_id where c.id = ?1",
            )?;
            for name in persona.query_map([chat_id], |row| row.get(0))? {
                names.push(name?);
            }
            Ok(names)
        })?)
    }
}
