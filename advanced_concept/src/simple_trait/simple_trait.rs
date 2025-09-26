pub trait  Sendable {
    fn send(&self);
}
struct Email {
    recipient: String,
    subject: String,
    body: String,
}
impl Sendable for Email {
    fn send(&self) {
        println!("Sending email to {}: {} - {}", self.recipient, self.subject, self.body);
    }
}

struct SMS {
    phone_number: String,
    message: String,
}
impl Sendable for SMS {
    fn send(&self) {
        println!("Sending SMS to {}: {}", self.phone_number, self.message);
    }
}
struct PushNotification {
    device_id: String,
    message: String,
}
impl Sendable for PushNotification {
    fn send(&self) {
        println!("Sending push notification to {}: {}", self.device_id, self.message);
    }
}
fn send_message(item: &impl Sendable) {
    item.send();
}
fn log_message<T: Sendable>(item: &T) {
    item.send();
}

pub fn run() {
    let email = Email {
        recipient: String::from("abc@gmail.com"),
        subject: String::from("Hello"),
        body: String::from("This is a test email."),
    };
    let sms = SMS {
        phone_number: String::from("1234567890"),
        message: String::from("This is a test SMS."),
    };
    let push_notification = PushNotification {
        device_id: String::from("device123"),
        message: String::from("This is a test push notification."),
    };
    send_message(&email);
    log_message(&email);
    let sendables: Vec<Box<dyn Sendable>> = vec![
        Box::new(email),
        Box::new(sms),
        Box::new(push_notification),
    ];
    for sendable in sendables {
        sendable.send();
    }
}