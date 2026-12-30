use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Exile each creature with power [greater / less] than the number of cards in your hand." (CR 608.2h, 701.13a): the hand and
/// every power are read as the spell resolves, when the spell is on the stack and not in the hand, and the creatures are
/// exiled at once. Equal power is neither greater nor less.
fn exile_where(g: &mut dyn Game, item: &StackItem, counts: fn(i32, i32) -> bool) {
    let hand = g.state().zone(Zone::hand(item.controller)).len() as i32;
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && counts(chars.power.unwrap_or(0), hand)
        })
        .collect();
    g.exile_all(&creatures);
}

fn greater(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_where(g, item, |power, hand| power > hand);
    Ok(())
}

fn less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_where(g, item, |power, hand| power < hand);
    Ok(())
}

/// Choose one (CR 700.2).
static MODAL: ModalDef = modes(&[
    mode(greater, "Exile each creature with power greater than the number of cards in your hand."),
    mode(less, "Exile each creature with power less than the number of cards in your hand."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::NIGHTMARE_UNMAKING };
