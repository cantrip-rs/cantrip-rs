use cantrip_api::*;
use cantrip_mechanics::{dash, delayed, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Exile the token at end of combat" (CR 603.7, 111.7): the delayed ability is the card's number 1, after the Dash return.
const EXILE_THAT_TOKEN_AT_END_OF_COMBAT: AbilityDef = delayed_trigger(delayed::exile_subject, "Exile the token at end of combat.");

/// "Create a token that's a copy of another target attacking creature and that's tapped and attacking" (CR 707.2, 508.4): the
/// copiable values of the target as the ability resolves, tapped and attacking; its controller chooses what it attacks as it
/// enters (`create_token_copies_attacking`). Then the token is exiled at end of combat (`delayed::at_end_of_combat_about`),
/// and so is every one a token doubler makes, by the one ability (the 2014-11-24 ruling).
fn copy_another_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(original) = targets::object(g, item, 0) else { return Ok(()) };
    let tokens = g.create_token_copies_attacking(g.copiable_values(original), item.controller, 1, true, None)?;
    delayed::at_end_of_combat_about(g, item, 1, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        copy_another_attacker,
        "Whenever this creature attacks, create a token that's a copy of another target attacking creature and that's tapped and attacking. Exile the token at end of combat.",
    )
    .targets(&[targets::ANOTHER_ATTACKING_CREATURE])],
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{2}{R}{R}"), "Dash {2}{R}{R}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN, EXILE_THAT_TOKEN_AT_END_OF_COMBAT],
    ..oracle::FLAMERUSH_RIDER
};
