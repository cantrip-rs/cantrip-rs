use cantrip_api::*;
use cantrip_mechanics::{delayed, pump, targets, trample_until_end_of_turn};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature you control gains trample and gets +X/+0, where X is its power. Sacrifice it at the beginning of
/// the next end step." X is its power as the spell resolves (CR 608.2h); a negative power counts as 0 (CR 107.1b). The sacrifice is a
/// delayed trigger about that creature (CR 603.7a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.chars(creature).power.unwrap_or(0).max(0);
    instruction(g, |g| {
        pump(g, item.object, creature, x, 0);
        trample_until_end_of_turn(g, item.object, creature);
    });
    g.end_sentence();
    delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice it at the beginning of the next end step.")],
    ..oracle::FATAL_FRENZY
};
