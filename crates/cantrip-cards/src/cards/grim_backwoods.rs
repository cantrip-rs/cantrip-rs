use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}{B}{G}, {T}").and(sacrifice(1, targets::filters::creature)),
            |g, item| effects::draw(g, item, 1),
            "{2}{B}{G}, {T}, Sacrifice a creature: Draw a card.",
        ),
    ],
    ..oracle::GRIM_BACKWOODS
};
