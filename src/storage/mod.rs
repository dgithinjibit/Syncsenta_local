/// SyncSenta Local - Storage Module
/// 
/// Exports the sled database persistence layer for chat history

pub mod sled_db;

pub use sled_db::{ChatMessage, ChatStorage, MessageRole};
