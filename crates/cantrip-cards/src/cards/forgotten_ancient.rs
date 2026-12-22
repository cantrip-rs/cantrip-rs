use cantrip_api::*;
use cantrip_mechanics::{choose, counters, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts a spell" (CR 601.2i, 603.2): any player's spell, its controller's own and an opponent's alike. A
/// spell cast, not a copy (CR 707.10).
fn a_player_casts_a_spell(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    if matches!(event, Event::SpellCast { .. }) { Fired::PLAIN } else { None }
}

/// "You may move any number of +1/+1 counters from this creature onto other creatures." Not targeted: as the ability
/// resolves its controller chooses how many and onto which creatures (its ruling; CR 608.2d) - any creatures but this one,
/// whoever controls them - and choosing none is not moving any. A counter is moved by removing it from this creature and
/// putting it onto the other (CR 122.5), all of them by one instruction (`Game::move_counters_together`): one chosen for a
/// creature that can't have it put on it isn't moved, and stays here; the rest go on as one placement on each creature, all
/// put together, so "one or more counters are put on one or more" sees one event (CR 603.2c). A creature no longer on the
/// battlefield is a new object with no counters (CR 400.7): nothing to move, and no number to ask.
fn move_counters_onto_other_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    let here = if g.is_on_battlefield(this) { g.obj(this).counters(CounterKind::PlusOne) } else { 0 };
    let others: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| id != this && g.chars(id).is(CardType::Creature)).collect();
    if here <= 0 || others.is_empty() {
        return Ok(());
    }
    let n = choose::number(g, item.controller, this, 0, here as u32, "How many +1/+1 counters to move onto other creatures")?;
    let shares = counters::choose_shares(g, item.controller, this, &others, CounterKind::PlusOne, n)?;
    let moves: Vec<_> = shares.into_iter().map(|(creature, kind, count)| (this, creature, kind, count)).collect();
    g.move_counters_together(&moves);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::SPELL_CAST, a_player_casts_a_spell),
            effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
            "Whenever a player casts a spell, you may put a +1/+1 counter on this creature.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            move_counters_onto_other_creatures,
            "At the beginning of your upkeep, you may move any number of +1/+1 counters from this creature onto other creatures.",
        ),
    ],
    ..oracle::FORGOTTEN_ANCIENT
};
