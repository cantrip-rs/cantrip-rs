use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(discard_cards(1), regenerate::this_effect, "Discard a card: Regenerate this creature.")],
    ..oracle::PATCHWORK_GNOMES
};
