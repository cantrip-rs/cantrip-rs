use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{W}{U}").and(TAP).and(sacrifice(1, offering::of_subtype::<{ lands::sub(Subtype::Bird) }>)), effects::draw_a_card, "{W}{U}, {T}, Sacrifice a Bird: Draw a card."),
    ],
    ..oracle::SEASIDE_HAVEN
};
