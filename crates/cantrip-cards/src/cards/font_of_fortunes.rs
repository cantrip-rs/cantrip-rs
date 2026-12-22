use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{U}").and(SACRIFICE_THIS),
            |g, item| effects::draw(g, item, 2),
            "{1}{U}, Sacrifice this enchantment: Draw two cards.",
        ),
    ],
    ..oracle::FONT_OF_FORTUNES
};
