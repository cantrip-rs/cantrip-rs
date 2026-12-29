use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Red]), "{T}: Add {B} or {R}."),
        ability(cost("{B/R}{B/R}{B/R}{B/R}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 2), "{B/R}{B/R}{B/R}{B/R}, {T}, Sacrifice this artifact: Draw two cards."),
    ],
    ..oracle::RAKDOS_LOCKET
};
