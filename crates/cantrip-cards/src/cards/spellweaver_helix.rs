use cantrip_api::*;
use cantrip_mechanics::{copy, effects, same_name, targets, triggers};
use cantrip_oracle as oracle;

fn sorcery_card(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Sorcery])
}

fn another_sorcery_card_in_the_same_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    sorcery_card(q, asker, t) && targets::another_card_in_the_same_graveyard(q, asker, t)
}

/// "You may exile two target sorcery cards from a single graveyard" (CR 115.1, 601.2c, 607.2a, 608.2b): both together, or the one
/// still a legal target.
fn may_exile_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = targets::legal_objects(g, item);
    if !cards.is_empty() && effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        g.exile_with(&cards, g.linked(item), false);
    }
    Ok(())
}

/// "Whenever a player casts a card, if it has the same name as one of the cards exiled with this artifact" (CR 603.2, 603.4, 201.2):
/// any player, from anywhere; a copy that is cast is no card (CR 108.2, 707.12).
fn a_card_with_an_exiled_cards_name_is_cast(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, .. } = event else { return None };
    if !q.obj(*spell).is_card() {
        return None;
    }
    let named = q.exiled_with(q.linked_to(asker)).into_iter().any(|card| same_name(q, *spell, card));
    if named { Fired::about(Target::Object(*spell)) } else { None }
}

/// "You may copy the other. If you do, you may cast the copy without paying its mana cost" (CR 707.12, 608.2g): each card exiled
/// with this artifact but one that has the spell's name (two of one name: only one is copied, the 2004-12-01 ruling). Such a card
/// must still be there as this resolves (the intervening "if", CR 603.4); the spell is read as it last was if it has left the
/// stack. With only one card imprinted, or the other gone from exile, there is nothing to copy.
fn may_copy_the_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let exiled = g.exiled_with(g.linked(item));
    let Some(named) = exiled.iter().copied().find(|&card| same_name(g, spell, card)) else { return Ok(()) };
    for other in exiled.into_iter().filter(|&card| card != named) {
        if effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
            copy::may_cast_a_copy_without_paying(g, item.controller, other)?;
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_exile_them,
            "Imprint \u{2014} When this artifact enters, you may exile two target sorcery cards from a single graveyard.",
        )
        .targets(&[
            target(sorcery_card).labelled("First sorcery card (two, from a single graveyard)"),
            target(another_sorcery_card_in_the_same_graveyard).labelled("Second sorcery card, from the same graveyard"),
        ]),
        triggered(
            when_asked(EventMask::SPELL_CAST, a_card_with_an_exiled_cards_name_is_cast),
            may_copy_the_other,
            "Whenever a player casts a card, if it has the same name as one of the cards exiled with this artifact, you may copy the other. If you do, you may cast the copy without paying its mana cost.",
        ),
    ],
    ..oracle::SPELLWEAVER_HELIX
};
