use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

const ENCHANTED_PLAYERS_DRAW_STEP: Trigger =
    when(EventMask::STEP_BEGAN, |q, source, event| triggers::enchanted_players_step(q, source, event, Step::Draw));
const ENCHANTED_PLAYERS_END_STEP: Trigger =
    when(EventMask::STEP_BEGAN, |q, source, event| triggers::enchanted_players_step(q, source, event, Step::End));

/// "That player draws two additional cards" (CR 504.1, 121.2): on top of the draw step's own draw, which came first.
fn that_player_draws_two_additional_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.draw(player, 2);
    Ok(())
}

/// "That player discards their hand" (CR 701.9a), all of it at once.
fn that_player_discards_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.discard_hand(player);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ENCHANTED_PLAYERS_DRAW_STEP,
            that_player_draws_two_additional_cards,
            "At the beginning of enchanted player's draw step, that player draws two additional cards.",
        ),
        triggered(
            ENCHANTED_PLAYERS_END_STEP,
            that_player_discards_their_hand,
            "At the beginning of enchanted player's end step, that player discards their hand.",
        ),
    ],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_OBSESSION
};
