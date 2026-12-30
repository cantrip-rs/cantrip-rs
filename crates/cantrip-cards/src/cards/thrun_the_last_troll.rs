use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

// "{1}{G}: Regenerate Thrun." (CR 701.19a): the ability's source, if it remains the same permanent (CR 400.7).
// Hexproof and "This spell can't be countered." are keywords in the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}"), regenerate::this_effect, "{1}{G}: Regenerate Thrun.")],
    ..oracle::THRUN_THE_LAST_TROLL
};
