use cantrip_api::*;
use cantrip_mechanics::{megamorph, regenerate};
use cantrip_oracle as oracle;

// "{B}: Regenerate this creature." (CR 701.19a): the ability's source, if it remains the same permanent (CR 400.7).
// Megamorph {3}{B} (CR 702.37): turned face up for its megamorph cost, it gets a +1/+1 counter.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature.")],
    ways: &[megamorph::way(Cost::mana(mana("{3}{B}")), "Megamorph {3}{B}")],
    ..oracle::MARANG_RIVER_SKELETON
};
