use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::White]), "{T}: Add {R} or {W}."),
        ability(cost("{R/W}{R/W}{R/W}{R/W}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 2), "{R/W}{R/W}{R/W}{R/W}, {T}, Sacrifice this artifact: Draw two cards."),
    ],
    ..oracle::BOROS_LOCKET
};
