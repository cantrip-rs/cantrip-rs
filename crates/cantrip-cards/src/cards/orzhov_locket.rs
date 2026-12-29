use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::White, Color::Black]), "{T}: Add {W} or {B}."),
        ability(cost("{W/B}{W/B}{W/B}{W/B}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 2), "{W/B}{W/B}{W/B}{W/B}, {T}, Sacrifice this artifact: Draw two cards."),
    ],
    ..oracle::ORZHOV_LOCKET
};
