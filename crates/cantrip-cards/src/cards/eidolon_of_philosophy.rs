use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{6}{U}").and(SACRIFICE_THIS),
            |g, item| effects::draw(g, item, 3),
            "{6}{U}, Sacrifice this creature: Draw three cards.",
        ),
    ],
    ..oracle::EIDOLON_OF_PHILOSOPHY
};
