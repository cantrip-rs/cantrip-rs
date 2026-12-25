use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{U}, {T}: Put target creature you control on top of its owner's library." (CR 400.3, 602.2).
        ability(cost("{U}, {T}"), effects::put_first_target_on_top_of_library, "{U}, {T}: Put target creature you control on top of its owner's library.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        // "{R}, {T}: This creature deals 1 damage to any target and 1 damage to you." (CR 120.3).
        ability(cost("{R}, {T}"), effects::damage_target_and_you::<1, 1>, "{R}, {T}: This creature deals 1 damage to any target and 1 damage to you.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::SHADOW_GUILDMAGE
};
