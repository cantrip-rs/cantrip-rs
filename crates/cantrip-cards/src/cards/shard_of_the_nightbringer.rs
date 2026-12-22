use cantrip_api::*;
use cantrip_mechanics::triggers::{if_you_cast_it, THIS_ENTERS};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent loses half their life, rounded up. You gain life equal to the life lost this way." (CR 107.1a, 119.3): the gain
/// is the life the opponent actually lost, which an effect that changes the loss changes too (CR 608.2h).
fn drain_half_their_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let lost = effects::lose_half_their_life(g, opponent);
    g.gain_life(item.controller, lost);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // Drain Life is an ability word, with no rules meaning (CR 207.2c); "if you cast it" is an intervening "if" (CR 603.4).
    abilities: &[triggered(
        THIS_ENTERS,
        drain_half_their_life,
        "Drain Life \u{2014} When this creature enters, if you cast it, target opponent loses half their life, rounded up. You gain life equal to the life lost this way.",
    )
    .targets(&[targets::OPPONENT])
    .condition(if_you_cast_it)],
    ..oracle::SHARD_OF_THE_NIGHTBRINGER
};
