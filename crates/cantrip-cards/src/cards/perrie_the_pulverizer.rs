use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets, trample_until_end_of_turn, triggers::{THIS_ATTACKS, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "The number of different kinds of counters among permanents you control" (CR 122.1, 608.2h): each kind of counter counts
/// once if any permanent its controller controls carries one, read as the ability resolves. Counters on opponents' permanents
/// do not count.
fn kinds_of_counters_you_control(g: &dyn Game, player: PlayerId) -> i32 {
    let yours = g.permanents_of(player);
    CounterKind::ALL
        .iter()
        .filter(|&&kind| yours.iter().any(|&id| g.obj(id).counters(kind) > 0))
        .count() as i32
}

/// "Whenever Perrie attacks, target creature you control gains trample and gets +X/+X until end of turn" (CR 608.2h): X is the
/// count of different kinds of counters, read once as the ability resolves.
fn target_gains_trample_and_grows(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = kinds_of_counters_you_control(g, item.controller);
    instruction(g, |g| {
        trample_until_end_of_turn(g, item.object, creature);
        pump(g, item.object, creature, x, x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::put_counters_on_target::<{ CounterKind::Shield as usize }, 1>, "When Perrie enters, put a shield counter on target creature.")
            .targets(&[targets::CREATURE]),
        triggered(
            THIS_ATTACKS,
            target_gains_trample_and_grows,
            "Whenever Perrie attacks, target creature you control gains trample and gets +X/+X until end of turn, where X is the number of different kinds of counters among permanents you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::PERRIE_THE_PULVERIZER
};
