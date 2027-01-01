use cantrip_api::*;
use cantrip_mechanics::{choose, copy, effects, select, triggers};
use cantrip_oracle as oracle;

/// Body Thief: "you may exile a creature you control and put a takeover counter on it" (CR 701.13, 122.1): the counter goes on the card in
/// exile, so a token gets none, having ceased to exist, nor a card that went elsewhere. The creature is chosen as this resolves, not a target.
fn body_thief(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut creatures = g.permanents_of(you);
    creatures.retain(|&id| g.chars(id).is(CardType::Creature) && g.can_exile(id));
    if creatures.is_empty() || !effects::ask_may(g, you, item.object, Purpose::Optional)? {
        return Ok(());
    }
    let chosen = choose::select(g, you, item.object, Purpose::Exile, creatures, select::cards(select::exactly(1)))?;
    let exiled = g.exile_all(&chosen);
    let counters: Vec<(ObjectId, CounterKind, i32)> =
        exiled.into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).map(|card| (card, CounterKind::Takeover, 1)).collect();
    g.add_counters_together(&counters);
    Ok(())
}

/// "You may have The Master enter as a copy of a creature card in exile with a takeover counter on it" (CR 614.1c, 707.2): a choice, not a
/// target (CR 608.2d), whoever owns the card and whatever put the counter there.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let mut cards: Vec<ObjectId> = g.state().seats().flat_map(|p| g.state().zone(Zone::exile(p)).iter().copied()).collect();
    cards.retain(|&card| g.obj(card).counters(CounterKind::Takeover) > 0 && g.chars(card).is(CardType::Creature));
    copy::enter_as_copy_of_one_of(g, entry, &cards, |_, copy| copy, &copy::COPY_AS_ENTERS)
}

pub static CARD: CardDef = CardDef {
    enters_as_copy: Some(enter_as_copy),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        body_thief,
        "Body Thief \u{2014} When you cast this spell, you may exile a creature you control and put a takeover counter on it.",
    )],
    ..oracle::THE_MASTER_FORMED_ANEW
};
