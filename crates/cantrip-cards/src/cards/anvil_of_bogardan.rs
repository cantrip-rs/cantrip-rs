use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "... that player draws an additional card, then discards a card." (CR 121.1, 701.9): the player whose draw step it is; the
/// discard is made whether or not the draw was (the ruling).
fn draw_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    effects::player_draws_then_discards(g, player, item.object, 1, 1)
}

pub static CARD: CardDef = CardDef {
    // "Players have no maximum hand size" (CR 402.2): every player's is none.
    play_rules: &[PlayRule::MaximumHandSizeOf(|_, _, _| true, |_, _| None)],
    abilities: &[triggered(
        triggers::EACH_PLAYERS_DRAW_STEP,
        draw_then_discard,
        "At the beginning of each player's draw step, that player draws an additional card, then discards a card.",
    )],
    ..oracle::ANVIL_OF_BOGARDAN
};
