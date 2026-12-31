use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand and discards all [such] cards" (CR 701.20a, 701.9a): the whole hand is revealed, and
/// the cards that pass are discarded together.
fn reveals_and_discards_all(g: &mut dyn Game, item: &StackItem, passes: fn(&Chars) -> bool) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.reveal(player, &hand);
    let found: Vec<_> = hand.into_iter().filter(|&card| passes(&g.chars(card))).collect();
    g.discard_revealed(&found);
    Ok(())
}

/// "All colorless nonland cards" (CR 105.2c).
fn colorless_nonland(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    reveals_and_discards_all(g, item, |c| c.colors.is_empty() && !c.is(CardType::Land))
}

/// "All multicolored cards" (CR 105.2b): two or more colors.
fn multicolored(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    reveals_and_discards_all(g, item, |c| c.colors.iter().count() >= 2)
}

static MODAL: ModalDef = modes(&[
    mode(colorless_nonland, "Target opponent reveals their hand and discards all colorless nonland cards.").targets(&[targets::OPPONENT]),
    mode(multicolored, "Target opponent reveals their hand and discards all multicolored cards.").targets(&[targets::OPPONENT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SHATTER_ASSUMPTIONS };
