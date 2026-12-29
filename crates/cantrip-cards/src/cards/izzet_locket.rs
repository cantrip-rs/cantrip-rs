use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Blue, Color::Red]), "{T}: Add {U} or {R}."),
        ability(cost("{U/R}{U/R}{U/R}{U/R}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 2), "{U/R}{U/R}{U/R}{U/R}, {T}, Sacrifice this artifact: Draw two cards."),
    ],
    ..oracle::IZZET_LOCKET
};
