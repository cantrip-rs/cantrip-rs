use cantrip_api::*;
use cantrip_mechanics::{effects, pump, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, flip a coin. If you win the flip, this creature gets +1/+1 and gains flying until end of
/// turn." (CR 603.2, 705.1, 611.2a). The pump and the flying are one instruction, and do nothing once the creature has left.
fn flip_coin_if_win_flip(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won && is_live(g, item.object) {
        instruction(g, |g| {
            pump(g, item.object, item.object, 1, 1);
            effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::Flying);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        flip_coin_if_win_flip,
        "Whenever this creature attacks, flip a coin. If you win the flip, this creature gets +1/+1 and gains flying until end of turn.",
    )],
    ..oracle::SKYCLAW_THRASH
};
