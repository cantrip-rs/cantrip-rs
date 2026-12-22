use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Exile target attacking creature. Create a token that's a copy of that creature. Exile it at the beginning of the next end step."
/// (CR 701.13a, 707.2, 603.7c): the copy takes the creature's copiable values as they were on the battlefield, captured before the
/// exile; a target that has become illegal leaves the whole spell with nothing to do (CR 608.2b).
fn exile_and_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::legal_objects(g, item).first().copied() else { return Ok(()) };
    let values = g.copiable_values(creature);
    effects::exile_first_target(g, item)?;
    copy::create_token_copy_exiled_at_next_end_step(g, item, values, 0)
}

/// "If a white creature is attacking" (CR 506.4): any attacking creature that is white, of any player's.
fn a_white_creature_is_attacking(q: &dyn Query, asker: &Asker) -> bool {
    let white = q.words(asker.source).color(Color::White);
    q.state().attackers.iter().any(|a| q.chars(a.id).colors.has(white))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], exile_and_copy),
    ways: &[way(cost("{B}{B}"), ZoneKind::Hand, "Pay {B}{B}").condition(a_white_creature_is_attacking)],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::NEMESIS_TRAP
};
