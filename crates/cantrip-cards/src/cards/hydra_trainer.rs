use cantrip_api::*;
use cantrip_mechanics::{adapt, effects, exert, pump, targets};
use cantrip_oracle as oracle;

/// The number of counters on permanents the player controls, of every kind (CR 122.1), counted as the ability resolves.
fn counters_on_permanents_you_control(q: &dyn Query, player: PlayerId) -> i32 {
    q.state()
        .battlefield()
        .iter()
        .filter(|&&id| q.controller(id) == player)
        .map(|&id| effects::counters_on(q, id) as i32)
        .sum()
}

/// "target creature gets +X/+X until end of turn, where X is the number of counters on permanents you control." (CR 608.2h)
fn target_creature_gets_plus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = counters_on_permanents_you_control(g, item.controller);
    pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        exert::as_it_attacks(
            target_creature_gets_plus_x,
            "You may exert this creature as it attacks. When you do, target creature gets +X/+X until end of turn, where X is the number of counters on permanents you control.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            cost("{2}{G}"),
            adapt::adapt_this::<2>,
            "{2}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)",
        ),
    ],
    ..oracle::HYDRA_TRAINER
};
