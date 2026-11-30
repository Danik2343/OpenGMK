mod windows;
mod dialogs;

pub use dialogs::{show_message as show_message_dialog, show_question as show_question_dialog};

#[cfg(windows)]
pub use windows::{disk_free, disk_size, display_colour_depth, display_frequency, display_height, display_width};
