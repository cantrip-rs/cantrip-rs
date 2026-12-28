use cantrip_api::*;
use cantrip_mechanics::{effects, you_have_the_citys_blessing};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Ascend" (CR 702.131).
    ascend: true,
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{5}, {T}"), |g, item| effects::draw(g, item, 1), "{5}, {T}: Draw a card. Activate only if you have the city's blessing.")
            .condition(you_have_the_citys_blessing),
    ],
    ..oracle::ARCH_OF_ORAZCA
};
