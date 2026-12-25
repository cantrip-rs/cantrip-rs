use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_DIES, effects::all_creatures_get::<-1, -1>, "When this creature dies, all creatures get -1/-1 until end of turn."),
        ability(cost("{2}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{2}, Sacrifice this creature: Draw a card."),
    ],
    ..oracle::PLAGUE_DOGS
};
