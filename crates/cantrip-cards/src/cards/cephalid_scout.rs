use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(cost("{2}{U}").and(sacrifice(1, targets::filters::land)), |g, item| effects::draw(g, item, 1), "{2}{U}, Sacrifice a land: Draw a card."),
    ],
    ..oracle::CEPHALID_SCOUT
};
