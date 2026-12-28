use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        ability(
            cost("{R}, {T}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::FirstStrike]).0 }>,
            "{R}, {T}: Target legendary creature gains first strike until end of turn.",
        )
        .targets(&[targets::LEGENDARY_CREATURE]),
    ],
    ..oracle::SHINKA_THE_BLOODSOAKED_KEEP
};
