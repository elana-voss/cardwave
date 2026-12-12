//! The chats and what lives in them: the chats, their replies and prompts
//! (`chats`, its `reply`), the hook a reply passes after it is written
//! (`after`, FairCopy), memory, documents, attachments, the assistant, the
//! companion, chat pictures (`images`), figures, the prompt presets and NODES
//! (`nodes`);
//! `holding` keeps what is being worked on. Each module declares its storage
//! interface, which the store implements;
//! `chats::Storage` is every one of them together, what a function across
//! modules takes. `chats::Side` implements cw-coding's `ChatSide`.

pub mod after;
pub mod assistant;
pub mod attachments;
pub mod chats;
pub mod companion;
pub mod documents;
pub mod figures;
pub mod holding;
pub mod images;
pub mod memory;
pub mod nodes;
pub mod prompt_presets;
