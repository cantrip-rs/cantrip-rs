use cantrip_api::*;
use cantrip_mechanics::{effects, evolve, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CreateSquirrel", "create a 1/1 green Squirrel creature token?", "A 1/1 green Squirrel", "Create", "Don't create");

/// "You may create a 1/1 green Squirrel creature token" (CR 111.1, 603.5): asked each time the counters are put on it.
fn may_create_a_squirrel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        tokens::create(g, item.controller, &tokens::SQUIRREL, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        triggered(
            triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS,
            may_create_a_squirrel,
            "Whenever one or more +1/+1 counters are put on this creature, you may create a 1/1 green Squirrel creature token.",
        ),
    ],
    ..oracle::SCURRY_OAK
};

/// The Squirrel token it makes.
pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
