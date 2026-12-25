use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{U}{U}"), effects::draw_a_card, "{2}{U}{U}: Draw a card.")],
    ..oracle::TREASURE_TROVE
};
