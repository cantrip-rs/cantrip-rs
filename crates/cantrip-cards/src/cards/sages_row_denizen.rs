use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_creature_of_color_you_control_enters::<{ Color::Blue as u8 }>),
        effects::target_player_mills::<2>,
        "Whenever another blue creature you control enters, target player mills two cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::SAGES_ROW_DENIZEN
};
