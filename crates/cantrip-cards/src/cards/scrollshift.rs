use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_target_0_then_draw, targets};
use cantrip_oracle as oracle;

/// "Artifact, creature, or enchantment you control" (CR 115.1, 109.5).
fn artifact_creature_or_enchantment_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::artifact_creature_or_enchantment_filter(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "Exile up to one target ... you control, then return it to the battlefield under its owner's control. Draw a card." With no target
/// chosen the card is still drawn; with the one chosen illegal the spell doesn't resolve (the ruling, CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_creature_or_enchantment_you_control).between(0, 1)], exile_and_return_target_0_then_draw),
    ..oracle::SCROLLSHIFT
};
