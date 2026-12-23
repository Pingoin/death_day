//! State shared across the UI, and the actions that change it.

use std::fmt::Display;

use dioxus::prelude::*;

use crate::db::Database;
use crate::i18n::Language;
use crate::model::User;

/// What the main area shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    NewUser,
    User(String),
    EditUser(String),
    About,
}

impl Page {
    /// The page to open on: the first user if there is one, otherwise the new-user form.
    pub fn initial(users: &[User]) -> Self {
        users
            .first()
            .map_or(Self::NewUser, |user| Self::User(user.id.clone()))
    }

    /// Whether the sidebar entry for this user is the current one.
    pub fn is_for_user(&self, id: &str) -> bool {
        matches!(self, Self::User(current) | Self::EditUser(current) if current == id)
    }
}

/// Handle to the shared state. Copying it still refers to the same state.
#[derive(Clone, Copy)]
pub struct AppState {
    language: Language,
    database: Signal<Option<Database>>,
    users: Signal<Vec<User>>,
    page: Signal<Page>,
    error: Signal<Option<String>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            language: Language::detect(),
            database: Signal::new(None),
            users: Signal::new(Vec::new()),
            page: Signal::new(Page::NewUser),
            error: Signal::new(None),
        }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn is_ready(&self) -> bool {
        self.database.read().is_some()
    }

    pub fn page(&self) -> Page {
        self.page.read().clone()
    }

    pub fn users(&self) -> Vec<User> {
        self.users.read().clone()
    }

    pub fn user(&self, id: &str) -> Option<User> {
        self.users.read().iter().find(|user| user.id == id).cloned()
    }

    pub fn error(&self) -> Option<String> {
        self.error.read().clone()
    }

    pub fn open(&mut self, page: Page) {
        self.page.set(page);
    }

    /// Shows a storage failure to the user.
    pub fn report(&mut self, error: impl Display) {
        self.error.set(Some(error.to_string()));
    }

    /// Loads saved users, then picks the first page. Only then does the UI appear.
    pub async fn start(&mut self, database: Database) {
        match database.users().await {
            Ok(users) => {
                self.page.set(Page::initial(&users));
                self.users.set(users);
                self.database.set(Some(database));
            }
            Err(error) => self.report(error),
        }
    }

    /// Saves a new user and shows them.
    pub async fn add_user(&mut self, user: User) {
        let Some(database) = self.database() else {
            return;
        };
        let id = user.id.clone();
        match database.insert_user(&user).await {
            Ok(()) => self.reload_and_open(&database, Page::User(id)).await,
            Err(error) => self.report(error),
        }
    }

    /// Saves changes to a user and shows them.
    pub async fn update_user(&mut self, user: User) {
        let Some(database) = self.database() else {
            return;
        };
        let id = user.id.clone();
        match database.update_user(&user).await {
            Ok(()) => self.reload_and_open(&database, Page::User(id)).await,
            Err(error) => self.report(error),
        }
    }

    /// Deletes a user and shows the About page.
    pub async fn delete_user(&mut self, id: String) {
        let Some(database) = self.database() else {
            return;
        };
        match database.delete_user(&id).await {
            Ok(()) => self.reload_and_open(&database, Page::About).await,
            Err(error) => self.report(error),
        }
    }

    fn database(&self) -> Option<Database> {
        self.database.read().clone()
    }

    async fn reload_and_open(&mut self, database: &Database, page: Page) {
        match database.users().await {
            Ok(users) => {
                self.users.set(users);
                self.page.set(page);
                self.error.set(None);
            }
            Err(error) => self.report(error),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Gender;

    #[test]
    fn opens_on_the_first_user_when_there_is_one() {
        assert_eq!(Page::initial(&[]), Page::NewUser);
        let user = User::new("Ada".into(), Gender::Female, User::default_birth_date());
        assert_eq!(
            Page::initial(std::slice::from_ref(&user)),
            Page::User(user.id)
        );
    }

    #[test]
    fn sidebar_follows_the_user_being_viewed_or_edited() {
        assert!(Page::User("a".into()).is_for_user("a"));
        assert!(Page::EditUser("a".into()).is_for_user("a"));
        assert!(!Page::User("b".into()).is_for_user("a"));
        assert!(!Page::NewUser.is_for_user("a"));
    }
}
