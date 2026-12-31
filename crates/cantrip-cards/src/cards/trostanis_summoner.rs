use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 2/2 white Knight creature token with vigilance, a 3/3 green Centaur creature token, and a
/// 4/4 green Rhino creature token with trample" (CR 603.1, 111.1): one instruction, so the three are created together, one event for
/// what looks at "one or more tokens" (`create_one_of_each`).
fn create_a_knight_a_centaur_and_a_rhino(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_one_of_each(g, item, &[&tokens::KNIGHT, &tokens::GREEN_CENTAUR, &tokens::RHINO])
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
