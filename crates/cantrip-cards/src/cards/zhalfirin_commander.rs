use cantrip_api::*;
use cantrip_mechanics::{effects, flanking, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        ability(
            cost("{1}{W}{W}"),
            effects::target_creature_gets::<1, 1>,
            "{1}{W}{W}: Target Knight creature gets +1/+1 until end of turn.",
        )
        .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Knight) }>)]),
    ],
    ..oracle::ZHALFIRIN_COMMANDER
};
