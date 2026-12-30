use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CreateSoldiers", "create that many 1/1 white Soldier creature tokens?", "", "Create them", "Don't create them");

/// "You may create that many 1/1 white Soldier creature tokens" (CR 120.3, 608.2d, 111.1): as many as the damage dealt to you, all
/// created together.
fn may_create_that_many_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if ask_may(g, you, item.object, Purpose::Ask(&ASK))? {
        tokens::create(g, you, &tokens::SOLDIER, item.matched_damage_amount())?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ARE_DEALT_DAMAGE,
        may_create_that_many_soldiers,
        "Whenever you're dealt damage, you may create that many 1/1 white Soldier creature tokens.",
    )
    .damage_amount()],
    ..oracle::DARIEN_KING_OF_KJELDOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
