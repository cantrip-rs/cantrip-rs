use cantrip_api::*;
use cantrip_mechanics::{effects, statics::CREATURES_YOU_CONTROL_GET_PLUS_ONE, targets};
use cantrip_oracle as oracle;

/// "Target creature that dealt damage to you this turn" (CR 120.2): a creature that dealt damage to the Spear's controller
/// this turn, judged as it is chosen and again as the ability resolves. Damage that was prevented, or of amount zero, was not
/// dealt (CR 615.6). The creature is the object that dealt it, so one that left and came back is another (CR 400.7).
fn creature_that_dealt_damage_to_you_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.history().damage_dealt().any(|d| {
            d.source == id && d.target == Target::Player(asker.controller) && d.amount > 0
        }))
}

const CREATURE_THAT_DEALT_DAMAGE_TO_YOU_THIS_TURN: TargetSpec = target(creature_that_dealt_damage_to_you_this_turn);

pub static CARD: CardDef = CardDef {
    statics: &[CREATURES_YOU_CONTROL_GET_PLUS_ONE],
    abilities: &[ability(
        cost("{1}{W}{W}").and(TAP),
        effects::destroy_first_target,
        "{1}{W}{W}, {T}: Destroy target creature that dealt damage to you this turn.",
    )
    .targets(&[CREATURE_THAT_DEALT_DAMAGE_TO_YOU_THIS_TURN])],
    ..oracle::SPEAR_OF_HELIOD
};
