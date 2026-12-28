use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with defender" (CR 115.1, 702.3): a creature on the battlefield with defender as the layers give it now.
fn creature_with_defender(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).keywords.has(Keyword::Defender))
}

/// "Destroy target creature with defender." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_with_defender)], effects::destroy_first_target),
    ..oracle::CLEAR_A_PATH
};
