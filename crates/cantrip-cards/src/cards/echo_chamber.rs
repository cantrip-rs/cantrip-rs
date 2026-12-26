use cantrip_api::*;
use cantrip_mechanics::{delayed, haste_until_end_of_turn, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of that creature. That token gains haste until end of turn. Exile the token at the beginning of
/// the next end step." (CR 707.2, 611.2a, 603.7): the haste is no part of the copy, so a copy of the token has none.
fn copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let tokens = g.create_token_copies(creature, item.controller, 1)?;
    instruction(g, |g| {
        for &token in &tokens {
            haste_until_end_of_turn(g, item.object, token);
        }
    });
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}").and(TAP),
        copy_it,
        "{4}, {T}: An opponent chooses target creature they control. Create a token that's a copy of that creature. That token gains haste until end of turn. Exile the token at the beginning of the next end step. Activate only as a sorcery.",
    )
    .targets(&[targets::CREATURE_OF_AN_OPPONENTS_CHOICE_THEY_CONTROL])
    .sorcery_speed()],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile the token at the beginning of the next end step.")],
    ..oracle::ECHO_CHAMBER
};
