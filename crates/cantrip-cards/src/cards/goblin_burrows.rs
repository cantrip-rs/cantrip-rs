use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{T}: Add {C}." "{1}{R}, {T}: Target Goblin creature gets +2/+0 until end of turn." (CR 613.4c)
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}{R}").and(TAP), effects::target_creature_gets::<2, 0>, "{1}{R}, {T}: Target Goblin creature gets +2/+0 until end of turn.")
            .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Goblin) }>)]),
    ],
    ..oracle::GOBLIN_BURROWS
};
