//! The tray menu and notebook send the same commands to the runtime.
mod command;
pub mod garden;
pub mod menu;
pub mod panel;

use alice_walk::motion::StepAction;
pub use command::Command;
use command::id;

pub(super) fn step_label(step: StepAction) -> &'static str {
    match step {
        StepAction::None => "よじ登る（段差なし）",
        StepAction::Climb => "隣の窓によじ登る",
        StepAction::Catch => "隣の縁につかまる",
        StepAction::PullUp => "縁の上に戻る",
        StepAction::NoRoom => "上に空きがありません",
    }
}
