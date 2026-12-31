use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 2/2 colorless Shapeshifter creature token with changeling" (CR 603.1, CR 111.1): one
/// token under the ability's controller.
fn create_a_shapeshifter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SHAPESHIFTER_2_2, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_a_shapeshifter,
        "When this creature enters, create a 2/2 colorless Shapeshifter creature token with changeling.",
    )],
    ..oracle::IRREGULAR_COHORT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SHAPESHIFTER_2_2];
