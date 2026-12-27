use cantrip_api::*;
use cantrip_mechanics::{damage_target, fight, monarch, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Éomer enters with a +1/+1 counter on it for each other Human you control" (CR 614.1c, 122.6): counted as it enters, among the
/// permanents of the player it enters under. It is not on the battlefield yet, so it never counts itself, nor a Human entering
/// with it. Human is read through the words of its text (CR 612).
fn enters_with_a_counter_per_other_human(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let human = g.words(entering.object).subtype(Subtype::Human);
    let humans = g.permanents_of(entering.controller).into_iter().filter(|&id| g.chars(id).has_subtype(human)).count();
    entering.counters[CounterKind::PlusOne as usize] += humans as i32;
    Ok(())
}

/// "Target player becomes the monarch. Éomer deals damage equal to its power to any target." (CR 726.1, 120.3, 608.2b, 608.2h):
/// each target is judged on its own; the power is the one Éomer has as this resolves, or last had if it has left the battlefield.
fn monarch_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    monarch::target_player_becomes_the_monarch(g, item)?;
    g.end_sentence();
    let power = fight::damage_equal_to_power(g, item.object);
    damage_target(g, item, 1, power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_per_other_human),
    abilities: &[triggered(
        THIS_ENTERS,
        monarch_then_damage,
        "When \u{c9}omer enters, target player becomes the monarch. \u{c9}omer deals damage equal to its power to any target.",
    )
    .targets(&[targets::PLAYER, targets::ANY])],
    ..oracle::OMER_KING_OF_ROHAN
};
