use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, |g, item| effects::draw(g, item, 1), "{T}: Draw a card."),
    ],
    ..oracle::ARCHIVIST
};
