use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{R}{G}").and(TAP),
            effects::exile_this_and_first_target,
            "{1}{R}{G}, {T}: Exile this creature and target creature without flying that's attacking you.",
        )
        .targets(&[targets::CREATURE_WITHOUT_FLYING_ATTACKING_YOU]),
    ],
    ..oracle::GIANT_TRAP_DOOR_SPIDER
};
