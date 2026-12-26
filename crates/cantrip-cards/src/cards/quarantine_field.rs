use cantrip_api::*;
use cantrip_mechanics::{counters, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "For each isolation counter on it, exile up to one target nonland permanent an opponent controls until this enchantment leaves the
/// battlefield": as many targets as it has isolation counters when the trigger goes on the stack (CR 603.3d, 115.1), and the targets
/// still legal are exiled together and stay exiled until this enchantment leaves (CR 610.3). Nothing is exiled if it has
/// already left (CR 610.3b).
fn exile_the_targets_until_this_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = targets::legal_objects(g, item);
    if !chosen.is_empty() {
        g.exile_with(&chosen, g.linked(item), true);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::Isolation as usize }>),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_the_targets_until_this_leaves,
        "When this enchantment enters, for each isolation counter on it, exile up to one target nonland permanent an opponent controls until this enchantment leaves the battlefield.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS.between(0, TargetSpec::COUNTED)])
    .counted_by(counters::on_this::<{ CounterKind::Isolation as usize }>)],
    ..oracle::QUARANTINE_FIELD
};
