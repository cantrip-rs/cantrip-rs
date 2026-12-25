use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more nontoken creatures you control die, create a 2/1 white and black Inkling creature token with flying."
/// (CR 603.10a): one token for the whole group that died together, once each turn.
fn create_an_inkling(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::INKLING_2_1, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_creature_tokens,
        statics::plus_pt::<1, 1>,
        "Creature tokens you control get +1/+1.",
    )],
    abilities: &[triggered(
        triggers::NONTOKEN_CREATURE_YOU_CONTROL_DIES,
        create_an_inkling,
        "Whenever one or more nontoken creatures you control die, create a 2/1 white and black Inkling creature token with flying. This ability triggers only once each turn.",
    )
    .once_per_batch()
    .triggers_each_turn(1)],
    ..oracle::DRAMATIC_FINALE
};

pub static EXTRA: &[&CardDef] = &[&tokens::INKLING_2_1];
