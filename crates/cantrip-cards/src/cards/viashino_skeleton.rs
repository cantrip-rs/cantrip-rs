use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{B}").and(discard_cards(1)), regenerate::this_effect, "{1}{B}, Discard a card: Regenerate this creature.")],
    ..oracle::VIASHINO_SKELETON
};
