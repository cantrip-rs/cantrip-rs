use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls dies" (CR 700.4, 603.10a): it as it last was on the battlefield.
fn an_opponents_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying_under_an_opponent(q, me, event, |q, id| q.chars(id).is(CardType::Creature))
}

/// "Exile it with a hit counter on it" (CR 400.7, 122.1): the card it became, if it is still in the graveyard.
fn exile_it_with_a_hit_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let exiled: Vec<(ObjectId, CounterKind, i32)> = effects::exile_what_it_became(g, creature).into_iter().map(|card| (card, CounterKind::Hit, 1)).collect();
    g.add_counters_together(&exiled);
    Ok(())
}

/// "Assassins, Mercenaries, and Rogues you control": permanents, as the earlier layers made them, the types in the words of this card's
/// text (CR 612.2).
fn your_assassins_mercenaries_and_rogues(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    q.controller(affected) == q.controller(source)
        && [Subtype::Assassin, Subtype::Mercenary, Subtype::Rogue].into_iter().any(|subtype| so_far.has_subtype(words.subtype(subtype)))
}

/// Layer 6 (CR 613.1f): deathtouch, and this card's `delayed` ability.
fn have_deathtouch_and_the_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    cantrip_mechanics::statics::have_deathtouch(view, source, chars);
    cantrip_mechanics::statics::grant_delayed_ability(view, source, chars);
}

/// "You may remove a hit counter from a card that player owns in exile. If you do, draw a card and create two Treasure tokens." (CR
/// 608.2c-d, 122.1): any card with a hit counter, whatever put it there.
fn collect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let hits: Vec<ObjectId> = g.state().zone(Zone::exile(player)).iter().copied().filter(|&card| g.obj(card).counters(CounterKind::Hit) > 0).collect();
    let rule = select::Selection::of(select::up_to(1), &[]).called("card with a hit counter on it");
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, hits, rule)?;
    let removed = chosen.first().is_some_and(|&card| g.remove_counters(card, CounterKind::Hit, 1) > 0);
    g.end_sentence();
    if removed {
        effects::draw(g, item, 1)?;
        tokens::create(g, item.controller, &tokens::TREASURE, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, an_opponents_creature_dies),
        exile_it_with_a_hit_counter,
        "Whenever a creature an opponent controls dies, exile it with a hit counter on it.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        your_assassins_mercenaries_and_rogues,
        have_deathtouch_and_the_ability,
        "Assassins, Mercenaries, and Rogues you control have deathtouch and \"Whenever this creature deals combat damage to a player, you may remove a hit counter from a card that player owns in exile. If you do, draw a card and create two Treasure tokens.\"",
    )],
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        collect,
        "Whenever this creature deals combat damage to a player, you may remove a hit counter from a card that player owns in exile. If you do, draw a card and create two Treasure tokens.",
    )],
    ..oracle::MARI_THE_KILLING_QUILL
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
