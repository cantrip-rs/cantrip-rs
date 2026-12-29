use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        ability(cost("{G}, {T}"), effects::target_creature_gets::<1, 1>, "{G}, {T}: Target legendary creature gets +1/+1 until end of turn.")
            .targets(&[targets::LEGENDARY_CREATURE]),
    ],
    ..oracle::OKINA_TEMPLE_TO_THE_GRANDFATHERS
};
