use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with horsemanship" (CR 115.1, 702.31): a creature on the battlefield with horsemanship as the layers give it now.
fn creature_with_horsemanship(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).keywords.has(Keyword::Horsemanship))
}

/// "Destroy target creature with horsemanship." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_with_horsemanship)], effects::destroy_first_target),
    ..oracle::TRIP_WIRE
};
