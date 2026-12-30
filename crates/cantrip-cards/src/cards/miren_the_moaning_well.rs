use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}").and(TAP).and(sacrifice(1, filters::creature)),
            effects::gain_life_equal_sacrificed_creatures_toughness,
            "{3}, {T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.",
        ),
    ],
    ..oracle::MIREN_THE_MOANING_WELL
};
