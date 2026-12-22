use cantrip_api::*;
use cantrip_mechanics::{backup, triggers};
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed abilities below it, trample
/// (CR 702.19a) and the damage counters, until end of turn. Each of the three backups grants its own copy.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[Keyword::Trample], Some(0))
}

/// "Put that many +1/+1 counters on it" (CR 510.2, 122.1): the damage dealt to the player, the trigger's amount; a
/// creature that has left gets none (CR 400.7). Each instance of the ability (CR 113.2c) puts its own.
fn counters_for_the_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, item.matched_damage_amount() as i32);
    Ok(())
}

/// "Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it" (CR 510.2, 603.2): printed on
/// the card and granted to another creature by backup as its delayed ability (CR 702.165a).
const COUNTERS: AbilityDef = triggered(
    triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
    counters_for_the_damage,
    "Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it.",
)
.damage_amount();

const BACKUP_TEXT: &str = "When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following abilities until end of turn.";

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger(BACKUP_TEXT, backup), backup::trigger(BACKUP_TEXT, backup), backup::trigger(BACKUP_TEXT, backup), COUNTERS],
    delayed: &[COUNTERS],
    ..oracle::CONCLAVE_SLEDGE_CAPTAIN
};
