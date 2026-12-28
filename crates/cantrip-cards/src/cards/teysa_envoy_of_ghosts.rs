use cantrip_api::*;
use cantrip_mechanics::{effects, protection, tokens, triggers};
use cantrip_oracle as oracle;

/// "Destroy that creature. Create a 1/1 white and black Spirit creature token with flying" (CR 701.8, 111.1, 603.2): the creature that
/// dealt combat damage to you is destroyed if it is still a permanent (CR 400.7), and the token is made either way.
fn destroy_that_creature_and_create_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_subject(g, item)?;
    tokens::create_a_white_and_black_spirit(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_DEALS_COMBAT_DAMAGE_TO_YOU,
        destroy_that_creature_and_create_a_spirit,
        "Whenever a creature deals combat damage to you, destroy that creature. Create a 1/1 white and black Spirit creature token with flying.",
    )],
    statics: &[protection::from_type::<{ CardType::Creature as u8 }>("Protection from creatures")],
    ..oracle::TEYSA_ENVOY_OF_GHOSTS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
