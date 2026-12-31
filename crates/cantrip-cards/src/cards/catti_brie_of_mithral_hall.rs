use cantrip_api::pay::PayRule;
use cantrip_api::*;
use cantrip_mechanics::{attach, counters, effects, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Remove all +1/+1 counters from Catti-brie" as a cost (CR 118.3, 122.1): every one there is, with no number to announce.
static REMOVE_ALL_PLUS_ONE_COUNTERS: PayRule = counters::remove_all_from_this::<{ CounterKind::PlusOne as usize }>(|_, _| "Remove all +1/+1 counters".into());

/// "Put a +1/+1 counter on it for each Equipment attached to it" (CR 122.1, 301.5c): the Equipment attached to Catti-brie as
/// the attack trigger resolves (CR 608.2h), counted then.
fn a_counter_for_each_equipment_attached(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let host = item.object;
    let n = attach::equipment_attached_to(g, host).len();
    effects::counters_on_each(g, &[host], CounterKind::PlusOne, n as i32);
    Ok(())
}

/// "It deals X damage to target attacking or blocking creature an opponent controls, where X is the number of counters removed
/// this way" (CR 120.3): Catti-brie is the source, and X is the number its cost took off as the ability was activated
/// (`counted`). A target that is no longer legal takes none (CR 608.2b).
fn it_deals_the_counters_removed_to_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.target_legal(item, 0) {
        let target = g.state().target(item, 0);
        g.damage(item.object, target, item.counted as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            a_counter_for_each_equipment_attached,
            "Whenever Catti-brie attacks, put a +1/+1 counter on it for each Equipment attached to it.",
        ),
        ability(
            cost("{1}").and(part(&REMOVE_ALL_PLUS_ONE_COUNTERS, 1)),
            it_deals_the_counters_removed_to_target,
            "{1}, Remove all +1/+1 counters from Catti-brie: It deals X damage to target attacking or blocking creature an opponent controls, where X is the number of counters removed this way.",
        )
        .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE_AN_OPPONENT_CONTROLS])
        .counted_by(counters::on_this::<{ CounterKind::PlusOne as usize }>),
    ],
    ..oracle::CATTI_BRIE_OF_MITHRAL_HALL
};
