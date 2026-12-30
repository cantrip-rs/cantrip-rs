use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// Up to one card for each permanent type (CR 110.4), a card of several types standing for one of them.
fn one_for_each_permanent_type(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    select::one_card_to_a_slot(choice, targets::PERMANENT_CARD_TYPES.len(), |card, slot| q.chars(card).is(targets::PERMANENT_CARD_TYPES[slot]))
}

const BY_TYPE: Part = select::part(&(one_for_each_permanent_type as SelectFn), 0, "one of each permanent type");

/// "For each permanent type, return up to one card of that type from your graveyard to the battlefield. You lose 3 life for each card
/// returned this way. Exile Revival Experiment." Nothing is targeted; the cards enter together.
fn experiment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard = g.state().graveyard_cards(you).collect();
    let rule = select::cards(select::up_to(6)).with(BY_TYPE).called("permanent");
    let cards = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, graveyard, rule)?;
    let returning: Vec<(ObjectId, PlayerId)> = cards.into_iter().map(|card| (card, you)).collect();
    let returned = g.put_all_onto_battlefield(&returning)?;
    g.end_sentence();
    g.lose_life(you, 3 * returned.len() as i32);
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], experiment), ..oracle::REVIVAL_EXPERIMENT };
