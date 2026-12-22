use macdots_proto::chat_api::Health;

pub fn body() -> String {
    serde_json::json!(Health { ok: true }).to_string()
}
