//! Building blocks for the text search and `WHERE` clauses of list queries.

use sqlx::{Postgres, QueryBuilder};
use uuid::Uuid;

/// Appends `WHERE` for the first condition and `AND` for every following one.
pub struct WhereClause<'builder> {
    builder: &'builder mut QueryBuilder<Postgres>,
    started: bool,
}

impl<'builder> WhereClause<'builder> {
    /// Wraps `builder`, which must not yet contain a `WHERE` clause.
    pub fn new(builder: &'builder mut QueryBuilder<Postgres>) -> Self {
        Self {
            builder,
            started: false,
        }
    }

    /// Pushes the keyword for the next condition and returns the builder to append it to.
    pub fn condition(&mut self) -> &mut QueryBuilder<Postgres> {
        let keyword = if self.started { " AND " } else { " WHERE " };
        self.started = true;
        self.builder.push(keyword)
    }
}

/// Builds the pattern for a substring match with `LIKE`.
///
/// Wildcard characters in `q` are escaped, so they match themselves.
fn like_pattern(q: &str) -> String {
    let mut pattern = String::with_capacity(q.len() + 2);
    pattern.push('%');
    for character in q.chars() {
        if matches!(character, '\\' | '%' | '_') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

/// Appends `<column> LIKE <pattern>`, matching `q` as a substring of `column` ignoring case and
/// accents.
pub fn push_like(builder: &mut QueryBuilder<Postgres>, column: &'static str, q: &str) {
    builder
        .push(column)
        .push(" COLLATE case_accent_insensitive LIKE ")
        .push_bind(like_pattern(q));
}

/// Appends `<column> LIKE <pattern> OR id = <q>`, matching `q` as a substring of `column` or as
/// an exact id.
///
/// The id side matches nothing when `q` is not a UUID. The caller wraps the condition in
/// parentheses when it is combined with others.
pub fn push_text_or_id(builder: &mut QueryBuilder<Postgres>, column: &'static str, q: &str) {
    push_like(builder, column, q);
    builder.push(" OR id = ").push_bind(Uuid::parse_str(q).ok());
}
