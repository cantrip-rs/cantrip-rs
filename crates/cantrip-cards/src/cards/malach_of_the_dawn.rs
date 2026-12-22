use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}{W}{W}"), regenerate::this_effect, "{W}{W}{W}: Regenerate this creature.")],
    ..oracle::MALACH_OF_THE_DAWN
};
