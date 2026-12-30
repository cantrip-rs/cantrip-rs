use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target white creature that's attacking or blocking" (CR 115.1, 506.4, 509.1): the attacking-or-blocking filter, and white.
/// A Gideon planeswalker animated into a creature is a creature, so it can be the target.
fn white_attacking_or_blocking_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_or_blocking_creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(q.words(asker.source).color(Color::White)))
}

/// "Exile target white creature that's attacking or blocking. If it was a Gideon planeswalker, you gain 5 life." It was one if it had
/// the planeswalker type Gideon (CR 205.3j), which only a planeswalker can have (CR 205.3d), whatever its name, as it was before it was
/// exiled; the word Gideon is read through the spell's own words (CR 612.2). Nothing happens if the target is illegal (CR 608.2b).
fn exile_and_gain_five_if_gideon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let gideon = g.words(item.object).subtype(Subtype::Gideon);
    let was_a_gideon_planeswalker = g.chars(card).has_subtype(gideon);
    g.exile_all(&[card]);
    g.end_sentence();
    if was_a_gideon_planeswalker {
        g.gain_life(item.controller, 5);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(white_attacking_or_blocking_creature)], exile_and_gain_five_if_gideon),
    ..oracle::GIDEONS_DEFEAT
};
