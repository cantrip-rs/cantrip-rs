use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{G}").and(discard_cards(1)), regenerate::this_effect, "{G}, Discard a card: Regenerate this creature.")],
    ..oracle::CENTAUR_VETERAN
};
