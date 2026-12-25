use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each player sacrifices a nontoken creature of their choice" (CR 701.21a, 101.4): the Marauder is on
/// the battlefield as this resolves, so its controller may sacrifice it (and must, with no other nontoken creature).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::each_player_sacrifices_a_nontoken_creature,
        "When this creature enters, each player sacrifices a nontoken creature of their choice.",
    )],
    ..oracle::ACCURSED_MARAUDER
};
