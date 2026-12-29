use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature with defender" (CR 115.1, 702.3a), as the creature's abilities are now.
fn creature_with_defender(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).keywords.has(Keyword::Defender))
}

/// "When this creature enters, destroy target creature with defender." (CR 603.2, 701.8a)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::destroy_first_target,
        "When this creature enters, destroy target creature with defender.",
    )
    .targets(&[target(creature_with_defender)])],
    ..oracle::OGRE_GATECRASHER
};
