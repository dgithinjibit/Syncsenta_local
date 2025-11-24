#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_storage() {
        let storage = ChatStorage::new(None).unwrap();
        let msg = storage.save_message(
            MessageRole::User,
            "Test message".to_string()
        ).unwrap();
        assert_eq!(msg.id, 0);
    }

    #[test]
    fn test_conversation_history() {
        let storage = ChatStorage::new(None).unwrap();
        storage.save_message(MessageRole::User, "Q1".to_string()).unwrap();
        storage.save_message(MessageRole::Assistant, "A1".to_string()).unwrap();
        let history = storage.get_conversation_history().unwrap();
        assert_eq!(history.len(), 1);
    }
}