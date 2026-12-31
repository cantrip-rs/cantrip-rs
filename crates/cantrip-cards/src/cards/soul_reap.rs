use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Target nongreen creature" (CR 115.1, 105.2). "Green" is a word of the spell's text (CR 612.2).
fn nongreen_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::is_a_creature(q, t) && matches!(t, Target::Object(id) if !q.chars(id).colors.has(q.words(asker.source).color(Color::Green)))
}

/// "Destroy target nongreen creature. Its controller loses 3 life if you've cast another black spell this turn." (CR 601.2i, 608.2h):
/// asked as the spell resolves, so one cast in response counts, countered or not; its colour is as it was cast. The creature's
/// controller loses the life even if it was not destroyed.
fn destroy_and_drain_if_another_black_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    let black = g.words(item.object).color(Color::Black);
    let q: &dyn Query = &*g;
    if q.history().casts_by(item.controller).any(|cast| cast.spell != item.object && cast.chars(q).colors.has(black)) {
        g.lose_life(g.controller(creature), 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nongreen_creature)], destroy_and_drain_if_another_black_spell),
    ..oracle::SOUL_REAP
};
