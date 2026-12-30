use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another nontoken Vampire you control dies" (CR 700.4, 603.10a), looked back on: the ability is about the permanent that
/// died, from which "exile it" finds what it became (CR 400.7). The word Vampire is read through this card's text (CR 612.2).
fn another_nontoken_vampire_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { old, .. } if old != me.source && !q.obj(old).token => {
            triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Vampire) }>(q, me, event).and(Fired::about(Target::Object(old)))
        }
        _ => None,
    }
}

const EXILE_IT: Question =
    Question::new("Pay", "pay {cost} and exile {subject}?", "If you do, create a 1/1 black Bat creature token with flying", "Pay {cost}", "Don't pay");

/// "You may pay {1} and exile it. If you do, create a 1/1 black Bat creature token with flying. It gains [the ability]" (CR 118.12,
/// 611.2a): offered only while the card is still in the graveyard, since both are one choice, and no token is made when the card went
/// elsewhere than exile. The Bat gains the ability; a copy of it doesn't have it (CR 707.2). "The exiled card" is the one this grant is
/// linked to (CR 607.2a): of a doubled creation the first Bat holds it, and the others remember the first.
fn exile_it_for_a_bat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(vampire) = item.subject else { return Ok(()) };
    let cards: Vec<ObjectId> = g.found_all_after_move(vampire).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Graveyard)).collect();
    if cards.is_empty() || !g.may_pay(g.item_asker(item, item.controller), cards[0], cost("{1}"), &EXILE_IT)? {
        return Ok(());
    }
    let mut exiled = g.exile_all(&cards);
    exiled.retain(|&card| g.obj(card).zone.is(ZoneKind::Exile));
    if exiled.is_empty() {
        return Ok(());
    }
    let bats = tokens::create(g, item.controller, &tokens::BAT, 1)?;
    g.end_sentence();
    let returns_it = AbilityRef::delayed(item.ability.card, 0);
    let mut first = None;
    // "It gains ..." is one instruction for all the Bats made (CR 608.2c).
    instruction(g, |g| {
        for bat in bats {
            g.add_effect(item.object, bat, EffectKind::AddAbility(returns_it), Duration::Indefinite);
            let grants = g.state().effects.iter().filter(|e| e.kind == EffectKind::AddAbility(returns_it));
            let Some(stamp) = grants.map(|e| e.timestamp).max() else { continue };
            let by = Linked { object: bat, text: g.linked_card(returns_it.card), acquired: Acquired { by: AcquiredBy::Grant, stamp, ..Acquired::OWN } };
            match first {
                None => {
                    g.link_exiled(&exiled, by);
                    first = Some(bat);
                }
                Some(first) => g.remember_chosen_object(by, first),
            }
        }
    });
    Ok(())
}

/// The card exiled for the Bat whose ability `by` is, if it is still in exile: linked to it, or to the first of the Bats made with it.
fn the_exiled_card(g: &dyn Game, by: Linked) -> Vec<ObjectId> {
    let Some(first) = g.state().chosen_object(by) else { return g.exiled_with(by) };
    let exile = g.state().apnap().flat_map(|player| g.state().zone(Zone::exile(player)).to_vec());
    exile.filter(|&card| g.obj(card).exiled.is_some_and(|link| link.by == first && link.text == by.text)).collect()
}

/// "Sacrifice it and return the exiled card to the battlefield tapped" (CR 701.21a, 110.2a): under the control of the player whose
/// ability it is. The Bat is sacrificed though the card has left exile, and the card returns though the Bat is already gone.
fn sacrifice_it_and_return_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = the_exiled_card(g, g.linked(item));
    if g.can_sacrifice(item.controller, item.object) {
        g.sacrifice(item.controller, &[item.object]);
    }
    let returning: Vec<(ObjectId, PlayerId, bool)> = card.into_iter().map(|card| (card, item.controller, true)).collect();
    g.put_all_onto_battlefield_as(&returning)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward_discard("Ward\u{2014}Discard a card. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player discards a card.)"),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_nontoken_vampire_you_control_dies),
            exile_it_for_a_bat,
            "Whenever another nontoken Vampire you control dies, you may pay {1} and exile it. If you do, create a 1/1 black Bat creature token with flying. It gains \"When this token deals combat damage to a player, sacrifice it and return the exiled card to the battlefield tapped.\"",
        ),
    ],
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        sacrifice_it_and_return_the_exiled_card,
        "When this token deals combat damage to a player, sacrifice it and return the exiled card to the battlefield tapped.",
    )],
    ..oracle::TIMOTHAR_BARON_OF_BATS
};

pub static EXTRA: &[&CardDef] = &[&tokens::BAT];
