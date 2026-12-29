use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Blue, Color::Black]), "{T}: Add {U} or {B}."),
        ability(cost("{U/B}{U/B}{U/B}{U/B}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 2), "{U/B}{U/B}{U/B}{U/B}, {T}, Sacrifice this artifact: Draw two cards."),
    ],
    ..oracle::DIMIR_LOCKET
};
