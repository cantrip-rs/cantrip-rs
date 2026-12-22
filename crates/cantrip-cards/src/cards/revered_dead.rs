use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}"), regenerate::this_effect, "{W}: Regenerate this creature.")],
    ..oracle::REVERED_DEAD
};
