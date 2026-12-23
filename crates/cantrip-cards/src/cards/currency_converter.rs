use cantrip_api::*;
use cantrip_mechanics::{choose, madness, tokens};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Exile", "exile the discarded card from your graveyard?", "", "Exile it", "Leave it");

/// "You may exile that card from your graveyard": exiled with this artifact (CR 607.2a), where its other ability
/// finds it. A card that has left the graveyard since is not the card any more (CR 400.7), and one its madness ability has put
/// into the graveyard uncast is still the discarded card (CR 400.7k).
fn exile_discarded(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(discarded) = item.subject else { return Ok(()) };
    let card = madness::discarded_card_now(g, discarded);
    if !is_live(g, card) || !g.obj(card).zone.is(ZoneKind::Graveyard) {
        return Ok(());
    }
    if cantrip_mechanics::effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.exile_with(&[card], g.linked(item), false);
    }
    Ok(())
}

/// "Put a card exiled with this artifact into its owner's graveyard. If it's a land card, create a Treasure token. If
/// it's a nonland card, create a 2/2 black Rogue creature token." A lone card in the store is no choice; an empty store
/// does nothing at all. Whether it is a land is read while it is still in exile.
fn cash_in(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let store = g.exiled_with(g.linked(item));
    let Some(&first) = store.first() else { return Ok(()) };
    let mut chosen = first;
    if store.len() > 1 {
        let Some(card) = choose::card(g, item.controller, item.object, Purpose::PutIntoGraveyard, store)? else { return Ok(()) };
        chosen = card;
    }
    let land = g.chars(chosen).is(CardType::Land);
    g.put_into_graveyard(&[chosen]);
    if land {
        tokens::create_treasure(g, item.controller)
    } else {
        tokens::create(g, item.controller, &tokens::ROGUE, 1)?;
        Ok(())
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(cantrip_mechanics::triggers::YOU_DISCARD, exile_discarded, "Whenever you discard a card, you may exile that card from your graveyard."),
        ability(cost("{2}, {T}"), cantrip_mechanics::effects::loot, "{2}, {T}: Draw a card, then discard a card."),
        ability(TAP, cash_in, "{T}: Put a card exiled with this artifact into its owner's graveyard. If it's a land card, create a Treasure token. If it's a nonland card, create a 2/2 black Rogue creature token."),
    ],
    ..oracle::CURRENCY_CONVERTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &tokens::ROGUE];
