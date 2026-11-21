use tdf::TdfMap;

/// Structure for a message
pub struct Message {
    /// The end date of this message
    pub end_date: Option<String>,
    /// Path to the message image dds
    /// if left blank the game will use
    /// a default image
    pub image: Option<String>,
    /// The title of the message
    pub title: Option<String>,
    /// The message text content
    pub message: String,
    /// The message priority
    pub priority: u32,
    /// Unique identifier for this message so that when dismissed it wont
    /// be shown to the same user again
    pub tracking_id: Option<u32>,
    /// The type of message
    pub ty: MessageType,
}

/// Known types of messages
#[allow(unused)]
pub enum MessageType {
    /// Displayed on the main menu in the next tab on the terminal
    MenuTerminal,
    /// Displayed on the main menu in the scrolling text
    MenuScrolling,
    /// Large multiplayer full-screen notification
    /// with store button
    Multiplayer,
    /// Other unknown value
    Other(u8),
}

impl MessageType {
    fn value(&self) -> u8 {
        match self {
            Self::MenuTerminal => 0x0,
            Self::MenuScrolling => 0x3,
            Self::Multiplayer => 0x8,
            Self::Other(value) => *value,
        }
    }
}

impl Message {
    /// Appends this message to the provided map
    pub fn append(self, index: usize, map: &mut TdfMap<String, String>) {
        let langs = ["de", "es", "fr", "it", "ja", "pl", "ru"];
        let prefix = format!("MSG_{index}_");

        if let Some(end_date) = self.end_date {
            map.insert(format!("{prefix}endDate"), end_date);
        }

        if let Some(image) = self.image {
            map.insert(format!("{prefix}image"), image);
        }

        map.insert(format!("{prefix}message"), self.message.to_string());
        for lang in &langs {
            map.insert(format!("{prefix}message_{lang}"), self.message.to_string());
        }

        map.insert(format!("{prefix}priority"), self.priority.to_string());

        if let Some(title) = &self.title {
            map.insert(format!("{prefix}title"), title.to_string());
            for lang in &langs {
                map.insert(format!("{prefix}title_{lang}"), title.to_string());
            }
        }

        if let Some(tracking_id) = self.tracking_id {
            map.insert(format!("{prefix}trackingId"), tracking_id.to_string());
        }

        map.insert(format!("{prefix}type"), self.ty.value().to_string());
    }
}

/// Loads the messages that should be displayed to the client and
/// returns them in a list.
pub fn messages() -> TdfMap<String, String> {
    let intro = Message {
        end_date: None,
        image: None,
        title: Some("Pocket Relay".to_owned()),
        message: "You are connected to Pocket Relay <font color='#FFFF66'>(Desktop)</font>"
            .to_string(),
        priority: 1,
        tracking_id: Some(1),
        ty: MessageType::MenuTerminal,
    };

    let mut config = TdfMap::new();

    intro.append(1, &mut config);

    config
}
