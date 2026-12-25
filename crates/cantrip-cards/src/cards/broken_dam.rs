use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "A creature without horsemanship" (CR 702.31, 115.1): a creature that does not have horsemanship. A creature that has it can't
/// be targeted by this spell.
fn creature_without_horsemanship(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if !q.chars(id).keywords.has(Keyword::Horsemanship)) && (targets::CREATURE.filter)(q, asker, t)
}

/// "Tap one or two target creatures without horsemanship." (CR 701.26a, 608.2b): each still legal as it resolves is tapped.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_without_horsemanship).between(1, 2)], effects::tap_targets),
    ..oracle::BROKEN_DAM
};
