use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw a card. If you have nine or more cards in hand, flip this creature" (CR 608.2c, 710.4): the hand is counted once the card is drawn.
fn draw_a_card_then_flip_with_nine_cards_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    if g.hand_of(item.controller).len() >= 9 {
        effects::flip_self(g, item)?;
    }
    Ok(())
}

/// "Target player draws X cards, where X is the number of cards in your hand" (CR 608.2h): the hand is counted as the ability resolves.
fn target_player_draws_as_many_cards_as_you_hold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = g.hand_of(item.controller).len() as u32;
    effects::target_player_draws(g, item, 0, hand);
    Ok(())
}

/// Tomoya the Revealer, the flipped half (CR 710.1b): "{3}{U}{U}, {T}: Target player draws X cards, where X is the number of cards in your hand."
pub static FLIPPED: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{U}{U}").and(TAP),
        target_player_draws_as_many_cards_as_you_hold,
        "{3}{U}{U}, {T}: Target player draws X cards, where X is the number of cards in your hand.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::TOMOYA_THE_REVEALER
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}").and(TAP),
        draw_a_card_then_flip_with_nine_cards_in_hand,
        "{2}{U}, {T}: Draw a card. If you have nine or more cards in hand, flip this creature.",
    )],
    flip: Some(&FLIPPED),
    ..oracle::JUSHI_APPRENTICE
};
