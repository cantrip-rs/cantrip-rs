use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Target creature you control with flying" (CR 115.1, 702.9): a creature its controller controls with flying as the layers
/// give it now, and again as the ability resolves (CR 608.2b).
fn creature_you_control_with_flying(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if statics::creature_you_control(q, asker, id) && q.chars(id).has(Keyword::Flying))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_gets::<2, 0>,
        "When this creature enters, target creature you control with flying gets +2/+0 until end of turn.",
    )
    .targets(&[target(creature_you_control_with_flying)])],
    ..oracle::SPIRE_MANGLER
};
