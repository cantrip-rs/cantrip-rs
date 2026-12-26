use cantrip_api::*;
use cantrip_mechanics::{effects, same_name, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top five cards of your library" (CR 406.6, 607.2a): linked to this enchantment, or as many as the library has.
fn exile_the_top_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = top_of_library(g, item.controller, 5);
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// "Whenever you play a card with the same name as one of the exiled cards" (CR 305.1, 601.2i, 201.2): the trigger is about the card played.
fn you_play_a_card_named_as_one_exiled(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_play_a_card(q, me, event)?;
    let (Event::SpellCast { spell: played, .. } | Event::LandPlayed { land: played, .. }) = event else { return None };
    q.exiled_with(q.linked_to(me)).iter().any(|&card| same_name(q, card, *played)).then_some(())?;
    Fired::about(Target::Object(*played))
}

const TAKE_ONE: Question = Question::new("ReturnToHand", "put an exiled card with that name into its owner's hand?", "", "Put it into hand", "Leave it exiled");

/// "You may put one of those cards with that name into its owner's hand. Then if there are no cards exiled with this enchantment, sacrifice it.
/// If you do, take an extra turn after this one" (CR 608.2c, 701.21a): the "then" is followed whether or not a card was taken. An enchantment
/// that has left the battlefield can't be sacrificed, and gives no turn (the 2012-10-01 ruling).
fn may_take_one_then_sacrifice_if_none_are_left(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let linked = g.linked(item);
    if let Target::Object(played) = item.subject
        && let Some(card) = g.exiled_with(linked).into_iter().find(|&card| same_name(g, card, played))
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&TAKE_ONE))?
    {
        g.return_to_hand(&[card]);
    }
    if g.exiled_with(linked).is_empty() && !g.sacrifice(item.controller, &[item.object]).is_empty() {
        effects::take_an_extra_turn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, exile_the_top_five, "When this enchantment enters, exile the top five cards of your library."),
        triggered(
            when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), you_play_a_card_named_as_one_exiled),
            may_take_one_then_sacrifice_if_none_are_left,
            "Whenever you play a card with the same name as one of the exiled cards, you may put one of those cards with that name into its owner's hand. Then if there are no cards exiled with this enchantment, sacrifice it. If you do, take an extra turn after this one.",
        ),
    ],
    ..oracle::SEARCH_THE_CITY
};
