use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent discards a card. Then if that player has no cards in hand, flip this creature" (CR 608.2c, 701.9a, 710.4): the
/// hand is looked at after the discard, so one that was empty already counts too. Nothing if the opponent is no longer a legal
/// target (CR 608.2b).
fn discard_then_flip(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_discards::<1>(g, item)?;
    g.end_sentence();
    match targets::player(g, item, 0) {
        Some(player) if cards_in_hand(g, player) == 0 => effects::flip_self(g, item),
        _ => Ok(()),
    }
}

/// "That player loses 1 life for each card fewer than three in their hand" (CR 119.3), counted as this resolves (CR 608.2h).
fn lose_life_for_each_card_fewer_than_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let fewer = 3_usize.saturating_sub(cards_in_hand(g, player)) as i32;
    g.lose_life(player, fewer);
    Ok(())
}

/// Stabwhisker the Odious, the flipped half (CR 710.1b).
pub static FLIPPED: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        lose_life_for_each_card_fewer_than_three,
        "At the beginning of each opponent's upkeep, that player loses 1 life for each card fewer than three in their hand.",
    )],
    ..oracle::STABWHISKER_THE_ODIOUS
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(TAP),
        discard_then_flip,
        "{1}{B}, {T}: Target opponent discards a card. Then if that player has no cards in hand, flip this creature.",
    )
    .targets(&[targets::OPPONENT])],
    flip: Some(&FLIPPED),
    ..oracle::NEZUMI_SHORTFANG
};
