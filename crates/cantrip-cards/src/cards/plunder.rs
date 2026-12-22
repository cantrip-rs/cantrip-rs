use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets};
use cantrip_oracle as oracle;

/// "Target artifact or land" (CR 115.1): a permanent that is either (an artifact land counts once).
fn artifact_or_land(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && targets::filters::artifact_or_land(q, asker, id))
}

/// "Destroy target artifact or land." (CR 701.8a) Suspend 4 for {1}{R} (CR 702.62a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_or_land)], effects::destroy_first_target),
    abilities: &[suspend::ability(mana("{1}{R}"), "Suspend 4\u{2014}{1}{R}")],
    suspend: Some(SuspendDef { count: 4, cost: mana("{1}{R}") }),
    ..oracle::PLUNDER
};
