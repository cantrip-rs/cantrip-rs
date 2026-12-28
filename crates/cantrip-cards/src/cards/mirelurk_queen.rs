use cantrip_api::*;
use cantrip_mechanics::triggers::{A_NONLAND_CARD_IS_MILLED, THIS_ENTERS};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, target player gets two rad counters" (CR 122.1i).
fn target_player_gets_two_rad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.give_rad(player, 2);
    }
    Ok(())
}

/// "... draw a card, then put a +1/+1 counter on this creature" (CR 608.2c).
fn draw_then_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.end_sentence();
    effects::plus_one_counter_on_this(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, target_player_gets_two_rad, "When this creature enters, target player gets two rad counters.")
            .targets(&[targets::PLAYER]),
        triggered(
            A_NONLAND_CARD_IS_MILLED,
            draw_then_counter,
            "Whenever one or more nonland cards are milled, draw a card, then put a +1/+1 counter on this creature. This ability triggers only once each turn.",
        )
        .once_per_batch()
        .triggers_each_turn(1),
    ],
    ..oracle::MIRELURK_QUEEN
};
