use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        ability(cost("{B}, {T}"), effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Fear]).0 }>, "{B}, {T}: Target legendary creature gains fear until end of turn.")
            .targets(&[targets::LEGENDARY_CREATURE]),
    ],
    ..oracle::SHIZO_DEATHS_STOREHOUSE
};
