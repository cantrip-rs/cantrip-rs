use cantrip_api::*;
use cantrip_mechanics::{history::you_gained_life_this_turn, partner_with, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create two 1/1 white Warrior creature tokens." The two are created together, as one event (CR 111.1), by the
/// ability's controller. Outside a team game "your team" is that player alone.
fn make_two_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WARRIOR_WHITE, 2)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::WARRIOR_WHITE];

/// "At the beginning of each end step, if your team gained life this turn, create two 1/1 white Warrior creature tokens." The
/// trigger fires at every end step (CR 513.1), on either player's turn, and its intervening "if" is checked both when the end
/// step begins and as the ability would resolve (CR 603.4): life gained by any source this turn counts for "you" (CR 119.3).
pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Krav, the Unredeemed",
            "Partner with Krav, the Unredeemed (When this creature enters, target player may put Krav into their hand from their library, then shuffle.)"
        ),
        triggered(
            triggers::EACH_END_STEP,
            make_two_warriors,
            "At the beginning of each end step, if your team gained life this turn, create two 1/1 white Warrior creature tokens.",
        )
        .condition(you_gained_life_this_turn),
    ],
    ..oracle::REGNA_THE_REDEEMER
};
