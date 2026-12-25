use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "Exile all opponents' graveyards. You may cast spells from among those cards this turn, and mana of any type can be spent to cast
/// them. ... Exile Mnemonic Betrayal." The graveyards leave together, and the cards are remembered as exiled with this spell (CR
/// 607.2a), which is what the return asks about. Only casting is allowed, so no land among them can be played (CR 305.9).
fn exile_graveyards_and_allow_casting(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<ObjectId> = g.state().opponents(you).flat_map(|p| g.state().graveyard_cards(p)).collect();
    let exiled = g.exile_with(&cards, g.linked(item), false);
    g.end_sentence();
    for card in exiled {
        g.allow_play(card, you, PlayGrant { any_type: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    g.end_sentence();
    delayed::at_next_end_step(g, item, 0, Target::None);
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

/// "Return them to their owners' graveyards": the ones still in exile, together. A card that was cast and then exiled
/// again is a new object (CR 400.7), not one of them.
fn return_to_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let remaining = g.exiled_with(g.linked(item));
    g.put_into_graveyard(&remaining);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_graveyards_and_allow_casting),
    delayed: &[delayed_trigger(
        return_to_graveyards,
        "At the beginning of the next end step, if any of those cards remain exiled, return them to their owners' graveyards.",
    )
    .condition(triggers::a_card_is_exiled_with_this)],
    ..oracle::MNEMONIC_BETRAYAL
};
