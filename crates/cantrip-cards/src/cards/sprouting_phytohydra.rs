use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CreateCopy", "create a token that's a copy of {subject}?", "", "Create it", "Don't");

/// "You may create a token that's a copy of this creature" (CR 707.2, 608.2d): as it last was if the damage destroyed it (CR 608.2h).
fn may_copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        copy::create_token_copy_of_it(g, item, |_, values| values)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DEALT_DAMAGE,
        may_copy_it,
        "Whenever this creature is dealt damage, you may create a token that's a copy of this creature.",
    )],
    ..oracle::SPROUTING_PHYTOHYDRA
};
