use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

/// "When this creature leaves the battlefield, put a +1/+1 counter on each creature target player controls" (CR 603.10a, 122.1):
/// the creatures that player controls as the ability resolves (CR 608.2h).
fn counters_on_each_creature_target_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    effects::counters_on_creatures_you_control(g, player, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{3}{W}")), "Evoke {3}{W}")],
    abilities: &[
        evoke::sacrifice_trigger("When Meadowboon enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(
            THIS_LEAVES,
            counters_on_each_creature_target_player_controls,
            "When this creature leaves the battlefield, put a +1/+1 counter on each creature target player controls.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::MEADOWBOON
};
