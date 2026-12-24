use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, delayed, history, library, targets};
use cantrip_oracle as oracle;

/// "Target opponent reveals a card at random from their hand. If it's an instant or sorcery card, exile it. You may cast it without
/// paying its mana cost for as long as it remains exiled" (CR 701.20a, 118.9, 400.7): an empty hand reveals nothing. The permission is
/// to the card in exile, whose timing restrictions still apply, with X 0 for a cost with {X} (CR 107.3b); neither it nor the delayed
/// ability set up for the card needs this enchantment to stay (the ruling).
fn reveal_at_random_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let shown = cards_at_random_from_hand(g, opponent, 1);
    let Some(&card) = shown.first() else { return Ok(()) };
    g.reveal(opponent, &shown);
    g.end_sentence();
    if !library::instant_or_sorcery_card(g, card) {
        return Ok(());
    }
    let moved = g.exile_all(&[card]);
    let exiled = library::still_exiled(g, &moved);
    g.end_sentence();
    if let Some(&card) = exiled.first() {
        g.allow_play(card, item.controller, PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::Never, ..PlayGrant::CAST });
        delayed::at_next_end_step(g, item, 0, Target::Object(card));
    }
    Ok(())
}

/// "If you haven't cast it" (CR 603.4): asked of the card exiled as the end step begins and again as the ability resolves. A card that
/// left exile some other way hasn't been cast.
fn you_havent_cast_it(q: &dyn Query, asker: &Asker) -> bool {
    q.event_subject().object().is_some_and(|card| !history::played_card(q, card, asker.controller, EventMask::SPELL_CAST))
}

/// "Return it to its owner's hand" (CR 603.7c, 400.7): if it is still the card exiled.
fn return_uncast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let uncast = library::still_exiled(g, item.subject.object().as_slice());
    g.return_to_hand(&uncast);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{U}"),
        reveal_at_random_and_exile,
        "{3}{U}: Target opponent reveals a card at random from their hand. If it's an instant or sorcery card, exile it. You may cast it without paying its mana cost for as long as it remains exiled. At the beginning of the next end step, if you haven't cast it, return it to its owner's hand. Activate only as a sorcery.",
    )
    .targets(&[targets::OPPONENT])
    .sorcery_speed()],
    delayed: &[delayed_trigger(return_uncast, "At the beginning of the next end step, if you haven't cast it, return it to its owner's hand.").condition(you_havent_cast_it)],
    ..oracle::PLANESWALKERS_MISCHIEF
};
