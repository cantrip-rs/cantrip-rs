use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, statics, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters or dies" (CR 603.6a, 603.6c): the dies event is told apart by its subject, the card this
/// creature became in the graveyard, which that trigger can find (CR 400.7e).
fn this_enters_or_dies_about_what_it_became(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| match event {
        Event::ZoneChange { new, .. } if triggers::this_dies(q, me.source, event).is_some() => Fired::about(Target::Object(*new)),
        _ => None,
    })
}

/// "You may exile another creature card from your graveyard. When you do, ..." (CR 603.5, 603.12): chosen as this resolves (the
/// ruling). "Another" is other than "this creature" (CR 700.7): the dies trigger's is the card it became; the enters
/// trigger's is the permanent that entered, so a card it has since become in a graveyard is another object (CR 400.7).
fn may_exile_another_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let itself = if item.subject == Target::None { Vec::new() } else { g.found_all_after_move(item.object) };
    let cards: Vec<ObjectId> = g
        .state()
        .zone(Zone::graveyard(you))
        .iter()
        .copied()
        .filter(|&id| !g.obj(id).token && !g.obj(id).card_copy && !itself.contains(&id) && g.chars(id).is(CardType::Creature))
        .collect();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, cards, select::CREATURE_CARD)?;
    let exiled = g.exile_all(&chosen);
    if !exiled.is_empty() {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_about(item.object, you, AbilityRef::delayed(this, 0), &exiled);
    }
    Ok(())
}

/// "Put a +1/+1 counter on each creature you control other than this creature that shares a creature type with the exiled
/// card." (CR 205.3m, 608.2h): the card's types and your creatures as this resolves, all at once.
fn counters_on_the_kin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&card) = g.event_objects(item).first() else { return Ok(()) };
    let types = g.chars(card).subtypes;
    let kin: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature) && statics::shares_creature_type(types, g.chars(id).subtypes))
        .collect();
    effects::counters_on_each(g, &kin, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_enters_or_dies_about_what_it_became),
        may_exile_another_creature_card,
        "When this creature enters or dies, you may exile another creature card from your graveyard. When you do, put a +1/+1 counter on each creature you control other than this creature that shares a creature type with the exiled card.",
    )],
    delayed: &[delayed_trigger(
        counters_on_the_kin,
        "When you do, put a +1/+1 counter on each creature you control other than this creature that shares a creature type with the exiled card.",
    )],
    ..oracle::RESPLENDENT_MARSHAL
};
