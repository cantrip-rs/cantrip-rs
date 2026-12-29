use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}").and(TAP).and(sacrifice(1, targets::filters::artifact)),
            effects::gain_life_amount::<1>,
            "{1}, {T}, Sacrifice an artifact: You gain 1 life.",
        ),
    ],
    ..oracle::PHYREXIAS_CORE
};
