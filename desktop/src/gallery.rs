        let title_x = if self.stack.is_some() && !self.selecting { 60.0 } else { 32.0 };
        let mut fit = gallery_header_fit(
            screen.width(),
            title_x,
            title_width,
            self.selecting,
            screen.width() > screen.height(),
            self.stack.is_some(),
        );
        // The core chooses the adaptive actions; measure their translated labels here so Russian
        // and custom packs get enough width without changing the upstream action-selection rules.
        let more_alone = fit.buttons.len() == 1
            && fit.buttons.first().is_some_and(|button| button.action == GalleryAction::More);
        if !more_alone {
            for button in &mut fit.buttons {
                let measured = crate::look::text_width(
                    ui.painter(),
                    &button.label,
                    16.0,
                    Weight::Regular,
                ) + 24.0;
                button.width = button.width.max(measured);
            }
        }
        fit.capsule_width = fit.buttons.iter().map(|button| button.width).sum();