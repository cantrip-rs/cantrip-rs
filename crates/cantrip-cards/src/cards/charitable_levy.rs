use cantrip_api::*;
use cantrip_mechanics::{lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Noncreature spells cost {1} more to cast." (CR 601.2f), for every player. Abilities and lands (never cast) are not asked.
fn tax(q: &dyn Query, _source: ObjectId, _player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(id) if !q.chars(id).is(CardType::Creature) => CostDelta::more(1),
        _ => CostDelta::NONE,
    }
}

/// "Put a collection counter on this enchantment. Then if there are three or more collection counters on it, sacrifice it. If
/// you do, draw a card, then you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle."
/// (CR 122.1, 608.2c, 701.21a, 118.12): only its controller can sacrifice it (the ruling); without a sacrifice there is no draw
/// and no search.
fn collect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !targets::permanent(g, item.object) {
        return Ok(());
    }
    g.add_counters(item.object, CounterKind::Collection, 1);
    g.end_sentence();
    if g.obj(item.object).counters(CounterKind::Collection) < 3 || g.sacrifice(you, &[item.object]).permanents().is_empty() {
        return Ok(());
    }
    g.end_sentence();
    g.draw(you, 1);
    g.end_sentence();
    lands::may_search_for_a_plains_tapped(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[tax],
    abilities: &[triggered(
        triggers::A_PLAYER_CASTS_A_NONCREATURE_SPELL,
        collect,
        "Whenever a player casts a noncreature spell, put a collection counter on this enchantment. Then if there are three or more collection counters on it, sacrifice it. If you do, draw a card, then you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::CHARITABLE_LEVY
};
