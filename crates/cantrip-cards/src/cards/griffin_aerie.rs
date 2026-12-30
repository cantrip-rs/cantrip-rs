use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, if you gained 3 or more life this turn, create a 2/2 white Griffin creature token with
/// flying." (CR 603.4, 119.3): the controller's life gained this turn, checked as the step begins and again on resolution.
fn create_a_griffin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GRIFFIN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_a_griffin,
        "At the beginning of your end step, if you gained 3 or more life this turn, create a 2/2 white Griffin creature token with flying.",
    )
    .condition(history::you_gained_three_or_more_life_this_turn)],
    ..oracle::GRIFFIN_AERIE
};

pub static EXTRA: &[&CardDef] = &[&tokens::GRIFFIN];
