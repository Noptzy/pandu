const LINE_END: &str = "\r\n";
const END_OF_DATA: &str = ".\r\n";

#[must_use]
pub fn data_payload(message: &str) -> String {
    let mut payload = String::with_capacity(message.len() + END_OF_DATA.len());
    for line in message.lines() {
        if line.starts_with('.') {
            payload.push('.');
        }
        payload.push_str(line);
        payload.push_str(LINE_END);
    }
    payload.push_str(END_OF_DATA);
    payload
}
