use cantrip_api::*;
use cantrip_mechanics::{effects, you_have_the_citys_blessing};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ascend: true,
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{T}").and(SACRIFICE_THIS),
            effects::gain_life_then_draw::<3, 1>,
            "{T}, Sacrifice this artifact: You gain 3 life and draw a card. Activate only if you have the city's blessing.",
        )
        .condition(you_have_the_citys_blessing),
    ],
    ..oracle::ORAZCA_RELIC
};
