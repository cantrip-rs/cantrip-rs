use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create four 1/1 green Insect creature tokens with flying and deathtouch" (CR 111.1): the four are made together, under the
/// controller of the ability.
fn create_four_insects(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::INSECT_GREEN_FLYING_DEATHTOUCH, 4)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_four_insects,
        "When this creature enters, create four 1/1 green Insect creature tokens with flying and deathtouch.",
    )],
    ..oracle::HORNET_QUEEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT_GREEN_FLYING_DEATHTOUCH];
