use cantrip_api::*;
use cantrip_mechanics::{mana, targets, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target token you control. If that token is a Squirrel, instead create two tokens that are copies of
/// it." (CR 707.2, 111.1): the target is what is a Squirrel or not, as the ability resolves, whatever its copies will be.
fn copy_target_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(token) = targets::object(g, item, 0) else { return Ok(()) };
    let squirrel = g.chars(token).has_subtype(g.words(item.object).subtype(Subtype::Squirrel));
    g.create_token_copies(token, item.controller, if squirrel { 2 } else { 1 })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Any untapped tokens, those that came under your control this turn too (CR 302.6: only {T} asks); never Hazel, whom {T} taps.
        mana_ability(
            TAP.and(life(2)).and(tap_x_untapped(targets::token_you_control)),
            mana::announced_x_in_any_combination::<0b11111>(),
            "{T}, Pay 2 life, Tap X untapped tokens you control: Add X mana in any combination of colors.",
        )
        .x_is_mana_amount(),
        triggered(
            YOUR_END_STEP,
            copy_target_token,
            "At the beginning of your end step, create a token that's a copy of target token you control. If that token is a Squirrel, instead create two tokens that are copies of it.",
        )
        .targets(&[targets::TOKEN_YOU_CONTROL]),
    ],
    ..oracle::HAZEL_OF_THE_ROOTBLOOM
};
