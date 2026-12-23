use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target player loses X life, where X is this creature's power." The sacrifice is a cost, so X is the power it last had on the
/// battlefield, counters included (CR 113.7a, 608.2h), as the ability resolves.
fn target_player_loses_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = targets::power_or_last_known(g, item.object).max(0);
    g.lose_life(player, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_GAIN_LIFE, effects::plus_one_counter_on_this, "Whenever you gain life, put a +1/+1 counter on this creature."),
        ability(
            cost("{5}{B}{B}").and(SACRIFICE_THIS),
            target_player_loses_this_power,
            "{5}{B}{B}, Sacrifice this creature: Target player loses X life, where X is this creature's power.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::WALL_OF_LIMBS
};
