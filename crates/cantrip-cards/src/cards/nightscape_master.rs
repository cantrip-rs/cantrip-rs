use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{U}{U}, {T}: Return target creature to its owner's hand." (CR 400.3, 602.2).
        ability(cost("{U}{U}, {T}"), effects::return_first_target_to_hand, "{U}{U}, {T}: Return target creature to its owner's hand.")
            .targets(&[targets::CREATURE]),
        // "{R}{R}, {T}: This creature deals 2 damage to target creature." (CR 120.3).
        ability(cost("{R}{R}, {T}"), effects::damage_first_target::<2>, "{R}{R}, {T}: This creature deals 2 damage to target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::NIGHTSCAPE_MASTER
};
