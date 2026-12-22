use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_n(Mana::C, 3), "{T}: Add {C}{C}{C}."),
        ability(cost("{3}").and(TAP).and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 3),
            "{3}, {T}, Sacrifice this artifact: Draw three cards."),
    ],
    ..oracle::DREAMSTONE_HEDRON
};
