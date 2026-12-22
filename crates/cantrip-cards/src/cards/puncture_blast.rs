use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Puncture Blast deals 3 damage to any target." Wither works from any zone (CR 702.80c), so on a spell it makes the damage dealt to a
/// creature three -1/-1 counters; damage to a player or planeswalker is as usual.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<3>),
    ..oracle::PUNCTURE_BLAST
};
