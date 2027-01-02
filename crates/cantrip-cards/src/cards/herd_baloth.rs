use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CreateBeast", "create a 4/4 green Beast creature token?", "A 4/4 green Beast", "Create", "Don't create");

/// "You may create a 4/4 green Beast creature token" (CR 111.1, 603.5): asked each time counters are put on it.
fn may_create_a_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        tokens::create(g, item.controller, &tokens::BEAST_4_4, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS,
        may_create_a_beast,
        "Whenever one or more +1/+1 counters are put on this creature, you may create a 4/4 green Beast creature token.",
    )],
    ..oracle::HERD_BALOTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_4_4];
