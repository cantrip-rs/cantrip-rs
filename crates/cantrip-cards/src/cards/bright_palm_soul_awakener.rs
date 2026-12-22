use cantrip_api::*;
use cantrip_mechanics::{backup, combat, double, targets, triggers};
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed attack trigger below it, until
/// end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[], Some(0))
}

/// "Whenever this creature attacks, double the number of +1/+1 counters on target creature. That creature can't be blocked by
/// creatures with power 2 or less this turn" (CR 508.1, 603.2, 122.1). The second sentence is a resolved effect on the target,
/// with the block restriction as the card's first lasting rule (CR 509.1b, 611.2c). With the target illegal nothing happens (CR
/// 608.2b).
fn double_and_restrict(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    double::counters(g, &[creature], CounterKind::PlusOne);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::BlockRestriction { card: item.ability.card, index: 0 }, Duration::EndOfTurn);
    Ok(())
}

/// Printed on the card and granted to another creature by backup as its delayed ability (CR 702.165a).
const ATTACK: AbilityDef = triggered(
    triggers::THIS_ATTACKS,
    double_and_restrict,
    "Whenever this creature attacks, double the number of +1/+1 counters on target creature. That creature can't be blocked by creatures with power 2 or less this turn.",
)
.targets(&[targets::CREATURE]);

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.", backup), ATTACK],
    delayed: &[ATTACK],
    lasting_block_rules: &[combat::NO_POWER_TWO_OR_LESS_BLOCKERS],
    ..oracle::BRIGHT_PALM_SOUL_AWAKENER
};
