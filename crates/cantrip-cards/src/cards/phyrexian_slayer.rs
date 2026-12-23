use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_creature_of_color::<{ Color::White as u8 }>),
        effects::destroy_subject_no_regen,
        "Whenever this creature becomes blocked by a white creature, destroy that creature. It can't be regenerated.",
    )],
    ..oracle::PHYREXIAN_SLAYER
};
