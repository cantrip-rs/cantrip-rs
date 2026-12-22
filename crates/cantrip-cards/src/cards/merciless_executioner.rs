use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, each player sacrifices a creature of their choice." (CR 701.21a, 101.4): in turn order from
/// the active player each player chooses one of their creatures - the creature itself among its controller's (it is on the battlefield as the trigger resolves,
/// CR 603.6a) - and the chosen creatures are sacrificed together. A player with none sacrifices nothing, and nothing else
/// happens for them.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::each_player_sacrifices_creatures::<1>,
        "When this creature enters, each player sacrifices a creature of their choice.",
    )],
    ..oracle::MERCILESS_EXECUTIONER
};
