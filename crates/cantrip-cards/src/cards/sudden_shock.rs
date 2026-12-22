use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sudden Shock deals 2 damage to any target." (CR 120.3a, 120.3e): damage to a player loses that much life, damage to a
/// creature is marked on it; nothing if the target is no longer legal as the spell resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    // Split second (CR 702.61a): while it is on the stack, players can't cast spells or activate abilities that aren't mana
    // abilities; the core enforces it.
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[targets::ANY], effects::damage_first_target::<2>),
    ..oracle::SUDDEN_SHOCK
};
