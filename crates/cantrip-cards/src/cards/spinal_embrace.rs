use cantrip_api::*;
use cantrip_mechanics::{combat, delayed, haste_until_end_of_turn, targets};
use cantrip_oracle as oracle;

/// "Untap target creature you don't control and gain control of it. It gains haste until end of turn. At the beginning of the next end
/// step, sacrifice it. If you do, you gain life equal to its toughness." (CR 611.2a, 613.1b, 603.7): the control has no duration.
fn embrace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.untap(creature);
        g.gain_control(item.object, creature, item.controller, Duration::Indefinite);
    });
    g.end_sentence();
    haste_until_end_of_turn(g, item.object, creature);
    g.end_sentence();
    delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    Ok(())
}

/// The toughness is the one it last had on the battlefield (CR 608.2h); one below 0 gains no life (CR 107.1b). "If you do": nothing for
/// a creature that is gone, that another player controls, or that can't be sacrificed (CR 701.21a).
fn sacrifice_it_for_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if !g.sacrifice(item.controller, &[creature]).is_empty() {
        g.end_sentence();
        let toughness = g.chars(creature).toughness.unwrap_or(0);
        g.gain_life(item.controller, toughness.max(0));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Cast this spell only during combat." (CR 506.1).
    cast_only_if: Some(combat::activate_only_during_combat),
    spell: spell(&[targets::CREATURE_YOU_DONT_CONTROL], embrace),
    delayed: &[delayed_trigger(
        sacrifice_it_for_life,
        "At the beginning of the next end step, sacrifice it. If you do, you gain life equal to its toughness.",
    )],
    ..oracle::SPINAL_EMBRACE
};
