use cantrip_api::select::{part, Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{select, targets};
use cantrip_oracle as oracle;

/// "A nonland card from it or a card from their graveyard": a card in a graveyard may be anything (the ruling); one in the hand
/// must not be a land card.
fn nonland_in_hand_or_any_in_graveyard(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.obj(card).zone.is(ZoneKind::Graveyard) || !q.chars(card).is(CardType::Land))
}

const CARD_TO_EXILE: select::Selection = select::Selection::of(
    select::as_many_as_can(1),
    &[part(&(nonland_in_hand_or_any_in_graveyard as SelectFn), 0, "")],
)
.called("nonland card from their hand, or any card from their graveyard,");

/// "Target opponent reveals their hand. You choose a nonland card from it or a card from their graveyard. Exile that card. You
/// lose 1 life." (CR 701.20a, 701.13a, 608.2c): one is exiled if there is one to choose (CR 608.2d), and the life is lost either way.
fn remorse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(opponent)).to_vec();
    if !hand.is_empty() {
        g.reveal(opponent, &hand);
    }
    g.end_sentence();
    let shown: Vec<ObjectId> = hand.into_iter().chain(g.state().graveyard_cards(opponent)).collect();
    let chosen = cantrip_mechanics::choose::select(g, item.controller, item.object, Purpose::Exile, shown, CARD_TO_EXILE)?;
    g.exile_all(&chosen);
    g.end_sentence();
    g.lose_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], remorse), ..oracle::AGONIZING_REMORSE };
