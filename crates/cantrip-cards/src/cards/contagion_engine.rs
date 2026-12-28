use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this artifact enters, put a -1/-1 counter on each creature target player controls." (CR 115.1, 608.2b)
fn a_minus_counter_on_each_of_theirs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    effects::counters_on_creatures_you_control(g, player, CounterKind::MinusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, a_minus_counter_on_each_of_theirs, "When this artifact enters, put a -1/-1 counter on each creature target player controls.")
            .targets(&[targets::PLAYER]),
        ability(cost("{4}, {T}"), effects::proliferate_twice, "{4}, {T}: Proliferate twice."),
    ],
    ..oracle::CONTAGION_ENGINE
};
