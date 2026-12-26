use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{tokens, triggers::LANDFALL};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("MakeBird", "create a 1/1 white Bird creature token with flying?", "Chosen as the ability resolves", "Create a Bird", "Don't");

/// "you may create a 1/1 white Bird creature token with flying" (CR 603.2, 111.4, 608.2d): the "may" is asked as the trigger
/// resolves, and the token is created only if the controller says yes.
fn may_make_a_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        tokens::create_birds::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        may_make_a_bird,
        "Landfall \u{2014} Whenever a land you control enters, you may create a 1/1 white Bird creature token with flying.",
    )],
    ..oracle::EMERIA_ANGEL
};
