use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(discard_cards(1), effects::transform_self, "Discard a card: Transform this creature. Activate only once each turn.")
        .once_each_turn()],
    ..oracle::HEIR_OF_FALKENRATH
};
