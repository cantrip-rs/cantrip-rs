use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target player loses life equal to the number of +1/+1 counters on it" (CR 119.3): the counters on Maga as the ability resolves,
/// or as it last was on the battlefield if it has left (CR 608.2h, 113.7a).
fn target_player_loses_life_equal_to_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.lose_life(player, g.state().obj(item.object).counters(CounterKind::PlusOne));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        target_player_loses_life_equal_to_its_counters,
        "When Maga enters, target player loses life equal to the number of +1/+1 counters on it.",
    )
    .targets(&[targets::PLAYER])],
    // "Maga enters with X +1/+1 counters on it" (CR 614.1c, 107.3m)
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    ..oracle::MAGA_TRAITOR_TO_MORTALS
};
