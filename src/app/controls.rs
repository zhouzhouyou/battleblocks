use super::*;
impl Session {
    pub(super) fn controls(&mut self, frame: &mut Frame) {
        if self.rogue_dialog_input(frame) {
            return;
        }
        let old_zh = self.zh;
        frame.ui_consumed = if !frame.was_console_open && !self.console.open {
            self.interface.input(
                frame.pointer,
                self.choosing,
                &mut self.muted,
                &mut self.paused,
                &mut self.zh,
            )
        } else {
            false
        };
        if let Some(audio) = &self.audio {
            audio.muted(self.muted);
            audio.volume(self.interface.volume);
            audio.channel_volumes(self.interface.sound_levels());
        }
        frame.pause_click = false;
        if self.paused
            && !self.roguelike_between_battles()
            && !self.choosing
            && !frame.was_console_open
            && !self.console.open
            && !frame.ui_consumed
            && self.interface.panel.is_none()
            && is_mouse_button_pressed(MouseButton::Left)
        {
            for i in 0..4 {
                if ui::pause_rect(i).contains(frame.pointer) {
                    frame.pause_click = true;
                    match i {
                        0 => self.paused = false,
                        1 => self.request_selection(),
                        2 => frame.restart_command = true,
                        _ => self.interface.panel = Some(ui::Panel::Settings),
                    }
                    break;
                }
            }
        }
        // Buttons on the victory/defeat box, which is drawn only while not paused.
        frame.over_click = false;
        if (self.hp == 0 || self.enemy == 0)
            && !self.roguelike_between_battles()
            && !self.paused
            && !self.choosing
            && !frame.pause_click
            && !frame.was_console_open
            && !self.console.open
            && !frame.ui_consumed
            && self.interface.panel.is_none()
            && is_mouse_button_pressed(MouseButton::Left)
        {
            if ui::game_over_rect(0).contains(frame.pointer) {
                frame.over_click = true;
                frame.restart_command = true;
            } else if ui::game_over_rect(1).contains(frame.pointer) {
                frame.over_click = true;
                self.enter_selection();
            }
        }
        frame.block_input = frame.was_console_open
            || self.console.open
            || frame.ui_consumed
            || frame.pause_click
            || frame.over_click;
        if self.rogue_dialog.is_some() {
            return;
        }
        if self.choosing && self.rogue_entry_input(frame) {
            frame.block_input = true;
            return;
        }
        if frame.key(KeyCode::L) {
            self.zh = !self.zh;
        }
        if frame.key(KeyCode::P) {
            self.paused = !self.paused;
        }
        if frame.key(KeyCode::M) {
            self.muted = !self.muted;
            if let Some(audio) = &self.audio {
                audio.muted(self.muted);
                audio.volume(self.interface.volume);
                audio.channel_volumes(self.interface.sound_levels());
            }
        }
        if frame.key(KeyCode::E) {
            if self.rogue.is_none() {
                self.enter_selection();
            } else if self.interface.panel.is_none() {
                self.request_selection();
                frame.block_input = true;
                return;
            }
        }
        if old_zh != self.zh {
            if let Some(audio) = &self.audio {
                audio.stop_speech();
            }
        }
        if !self.choosing && !self.roguelike_between_battles() {
            self.plan_hint_input(frame);
        }
        if self.rogue.is_some()
            && (frame.key(KeyCode::R) || (frame.pause_click && frame.restart_command))
        {
            self.request_rogue_start(roguelike::RunStart::Random);
            frame.block_input = true;
            return;
        }
        self.apply_restart_command(frame);
    }
    pub(super) fn apply_restart_command(&mut self, frame: &Frame) {
        if frame.key(KeyCode::R) || frame.restart_command {
            if self.rogue.is_some() {
                self.start_roguelike();
                return;
            }
            let before = self.snapshot();
            self.reset_battle();
            self.console
                .event("restart", "Restart battle", &before, &self.snapshot());
        }
    }
}
