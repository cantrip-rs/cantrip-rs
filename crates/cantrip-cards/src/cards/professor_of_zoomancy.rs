use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\"" (CR 603.6a,
/// 111.4): one Pest is created as the ability resolves; its own death ability is the Pest token's, not this creature's.
fn create_a_pest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PEST, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_a_pest,
        "When this creature enters, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\"",
    )],
    ..oracle::PROFESSOR_OF_ZOOMANCY
};

pub static EXTRA: &[&CardDef] = &[&tokens::PEST];
