use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{R}, {T}: This creature deals 1 damage to any target and 1 damage to you." (CR 120.3)
        ability(cost("{R}, {T}"), effects::damage_target_and_you::<1, 1>, "{R}, {T}: This creature deals 1 damage to any target and 1 damage to you.")
            .targets(&[targets::ANY]),
        // "{W}, {T}: Target creature gains first strike until end of turn."
        ability(cost("{W}").and(TAP), effects::first_target_gains_first_strike, "{W}, {T}: Target creature gains first strike until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::GRANGER_GUILDMAGE
};
