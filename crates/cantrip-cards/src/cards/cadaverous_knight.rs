use cantrip_api::*;
use cantrip_mechanics::{flanking, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[flanking::TRIGGER, ability(cost("{1}{B}{B}"), regenerate::this_effect, "{1}{B}{B}: Regenerate this creature.")],
    ..oracle::CADAVEROUS_KNIGHT
};
