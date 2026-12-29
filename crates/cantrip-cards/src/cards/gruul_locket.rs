use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::Green]), "{T}: Add {R} or {G}."),
        ability(cost("{R/G}{R/G}{R/G}{R/G}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 2), "{R/G}{R/G}{R/G}{R/G}, {T}, Sacrifice this artifact: Draw two cards."),
    ],
    ..oracle::GRUUL_LOCKET
};
