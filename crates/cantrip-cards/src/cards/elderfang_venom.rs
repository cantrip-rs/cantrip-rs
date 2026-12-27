use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::attacking_of_subtype_you_control::<{ lands::sub(Subtype::Elf) }>,
        statics::have_deathtouch,
        "Attacking Elves you control have deathtouch.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Elf) }>),
        effects::each_opponent_loses_life_you_gain_life::<1>,
        "Whenever an Elf you control dies, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::ELDERFANG_VENOM
};
