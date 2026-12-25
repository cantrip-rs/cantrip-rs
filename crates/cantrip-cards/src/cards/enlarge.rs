use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +7/+7 and gains trample until end of turn. It must be blocked this turn if able." (CR 611.2a, 702.19, 509.1c):
/// the pump and trample are the shared `effects::target_creature_gets_and_gains_trample`; the requirement is a lasting rule on the
/// target, and it is not added if the target is no longer legal as the spell resolves (CR 608.2b).
fn pump_trample_and_must_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_trample::<7, 7>(g, item)?;
    g.end_sentence();
    combat::target_creature_must_be_blocked_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_trample_and_must_be_blocked),
    lasting_rules: &[LastingRule { text: "It must be blocked this turn if able.", ..combat::MUST_BE_BLOCKED_THIS_TURN }],
    ..oracle::ENLARGE
};
