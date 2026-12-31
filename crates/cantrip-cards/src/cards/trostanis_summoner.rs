use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 2/2 white Knight creature token with vigilance, a 3/3 green Centaur creature token, and a
/// 4/4 green Rhino creature token with trample" (CR 603.1, 111.1): the three tokens are made under the ability's controller.
fn create_a_knight_a_centaur_and_a_rhino(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::KNIGHT, 1)?;
    tokens::create(g, item.controller, &tokens::GREEN_CENTAUR, 1)?;
    tokens::create(g, item.controller, &tokens::RHINO, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_a_knight_a_centaur_and_a_rhino,
        "When this creature enters, create a 2/2 white Knight creature token with vigilance, a 3/3 green Centaur creature token, and a 4/4 green Rhino creature token with trample.",
    )],
    ..oracle::TROSTANIS_SUMMONER
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT, &tokens::GREEN_CENTAUR, &tokens::RHINO];
