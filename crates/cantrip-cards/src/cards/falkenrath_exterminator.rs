use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it." (CR 510.2) and "{2}{R}: This creature deals
/// damage to target creature equal to the number of +1/+1 counters on this creature." The counters are read where the ability resolves
/// (CR 608.2h); the damage is dealt by this creature (CR 120.3). A target that has left, or is no longer legal, takes nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::plus_one_counter_on_this,
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
        ability(
            cost("{2}{R}"),
            damage_equal_to_its_counters,
            "{2}{R}: This creature deals damage to target creature equal to the number of +1/+1 counters on this creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::FALKENRATH_EXTERMINATOR
};

fn damage_equal_to_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.state().obj(item.object).counters(CounterKind::PlusOne).max(0) as u32;
    damage_target(g, item, 0, counters);
    Ok(())
}
