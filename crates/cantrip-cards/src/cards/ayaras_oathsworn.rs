use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

fn plus_one_counters(q: &dyn Query, this: ObjectId) -> i32 {
    q.obj(this).counters(CounterKind::PlusOne)
}

/// "If it has fewer than four +1/+1 counters on it" (CR 603.4): asked as the damage is dealt and again as the ability resolves.
fn has_fewer_than_four_counters(q: &dyn Query, asker: &Asker) -> bool {
    plus_one_counters(q, asker.source) < 4
}

/// "Put a +1/+1 counter on it. Then if it has exactly four +1/+1 counters on it, search your library for a card, put it into your
/// hand, then shuffle" (CR 122.1, 608.2c, 701.23): the counters are counted after the one is put, so a replacement that puts more
/// can pass four by.
fn grow_then_search_at_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    g.end_sentence();
    if plus_one_counters(g, item.object) == 4 {
        library::search_for_a_card_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        grow_then_search_at_four,
        "Whenever this creature deals combat damage to a player, if it has fewer than four +1/+1 counters on it, put a +1/+1 counter on it. Then if it has exactly four +1/+1 counters on it, search your library for a card, put it into your hand, then shuffle.",
    )
    .condition(has_fewer_than_four_counters)],
    ..oracle::AYARAS_OATHSWORN
};
