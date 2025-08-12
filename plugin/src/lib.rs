use crate::bindings::exports;

mod bindings {
    wit_bindgen::generate!({
        path: "../wit",
    });
    use super::GuestComponent;
    export!(GuestComponent);
}

struct GuestComponent;


#[derive(Debug, Clone, PartialEq, Eq)]
enum Message {
    Value1,
    Value2,
}

impl bindings::exports::testing::app::types::GuestMessage for Message {
    #[doc = " clone the message"]
    #[allow(async_fn_in_trait)]
    fn clone(&self) -> exports::testing::app::types::Message {
        exports::testing::app::types::Message::new(Clone::clone(self))
    }
}

impl bindings::exports::testing::app::types::Guest for GuestComponent {
    type Message = Message;
}

impl bindings::Guest for GuestComponent {
    #[allow(async_fn_in_trait)]
    fn consume_message(message: bindings::testing::app::types::Message) -> () {
        // no idea how to get the inner value
        println!("Consumed message: {:?}", message);
    }

    #[allow(async_fn_in_trait)]
    fn create_message() -> bindings::testing::app::types::Message {
        // no idea how to create message
        bindings::testing::app::types::Message::new(Message::Value1)
    }
}
