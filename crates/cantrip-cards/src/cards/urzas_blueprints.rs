use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{6}"), "Echo {6} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        ability(TAP, |g, item| effects::draw(g, item, 1), "{T}: Draw a card."),
    ],
    ..oracle::URZAS_BLUEPRINTS
};
