use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            TAP.and(SACRIFICE_THIS),
            effects::target_creature_gets::<-1, -2>,
            "{T}, Sacrifice this land: Target attacking creature without flying gets -1/-2 until end of turn.",
        )
        .targets(&[targets::ATTACKING_CREATURE_WITHOUT_FLYING]),
    ],
    ..oracle::QUICKSAND
};
