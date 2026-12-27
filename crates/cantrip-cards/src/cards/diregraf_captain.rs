use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>,
        statics::plus_pt::<1, 1>,
        "Other Zombie creatures you control get +1/+1.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Zombie) }>),
        effects::target_player_loses_life::<1>,
        "Whenever another Zombie you control dies, target opponent loses 1 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::DIREGRAF_CAPTAIN
};
