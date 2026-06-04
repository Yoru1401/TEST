#[macro_export]
macro_rules! ui_screen_root {
    ($commands:expr, $name:expr, $bg_color:expr) => {
        $commands.spawn((
            bevy::prelude::Name::new($name),
            univis_ui::prelude::UScreenRoot,
            univis_ui::prelude::UNode {
                width: univis_ui::prelude::UVal::Percent(100.0),
                height: univis_ui::prelude::UVal::Percent(100.0),
                background_color: $bg_color,
                ..Default::default()
            },
            univis_ui::prelude::ULayout {
                display: univis_ui::prelude::UDisplay::Flex,
                flex_direction: univis_ui::prelude::UFlexDirection::Column,
                align_items: univis_ui::prelude::UAlignItems::Center,
                justify_content: univis_ui::prelude::UJustifyContent::Center,
                ..Default::default()
            },
        ))
    };
}

#[macro_export]
macro_rules! ui_text {
    ($parent:expr, $text:expr, $font_size:expr, $color:expr) => {
        $parent.spawn((
            bevy::prelude::Name::new(format!("Text: {}", $text)),
            univis_ui::widget::text_label::UTextLabel {
                text: $text.into(),
                font_size: $font_size,
                color: $color,
                ..Default::default()
            },
        ))
    };
}

#[macro_export]
macro_rules! ui_button {
    ($parent:expr, $label:expr, $colors:expr, $action:expr, $observer:expr) => {
        $parent
            .spawn((
                bevy::prelude::Name::new(format!("{} Button", $label)),
                $action,
                $crate::ButtonBundle::new($colors.normal, $colors.hovered, $colors.pressed),
            ))
            .observe($observer)
            .with_children(|p| {
                p.spawn(univis_ui::widget::text_label::UTextLabel {
                    text: $label.into(),
                    font_size: 20.0,
                    color: bevy::color::Color::WHITE,
                    ..Default::default()
                });
            })
    };
}
