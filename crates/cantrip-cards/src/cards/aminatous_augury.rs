use cantrip_api::*;
use cantrip_mechanics::{choose, select, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top eight cards of your library. You may put a land card from among them onto the battlefield." (CR 406.1, 110.2a): as this
/// resolves, and it is no land played. "Until end of turn, for each nonland card type, you may cast a spell of that type from among the
/// exiled cards without paying its mana cost" (CR 601.3, 118.9): a card of several types is cast as any one of them (the rulings), at the
/// time it could be cast otherwise.
fn augur(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 8);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.end_sentence();
    let lands: Vec<ObjectId> = exiled.iter().copied().filter(|&card| g.chars(card).is(CardType::Land)).collect();
    if let Some(&land) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, lands, select::cards(select::up_to(1)))?.first() {
        g.put_onto_battlefield(land, you, false)?;
    }
    g.end_sentence();
    let grant = PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::EndOfTurn, spells: SpellsAllowed::OneOfEachCardType, ..PlayGrant::CAST };
    for card in exiled {
        g.allow_play(card, you, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], augur), ..oracle::AMINATOUS_AUGURY };
