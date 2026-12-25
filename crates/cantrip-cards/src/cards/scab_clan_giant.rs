use cantrip_api::*;
use cantrip_mechanics::{fight::this_fights_first_target, targets::CREATURE_AN_OPPONENT_CONTROLS, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "It fights target creature an opponent controls chosen at random" (CR 603.3d, 701.14a-b): the game picks the target as the ability
/// goes on the stack, among every legal target there is, whoever of your opponents controls it. The fight is as any other once the
/// ability resolves: none if either creature is gone.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        this_fights_first_target,
        "When this creature enters, it fights target creature an opponent controls chosen at random.",
    )
    .targets(&[CREATURE_AN_OPPONENT_CONTROLS.chosen_at_random()])],
    ..oracle::SCAB_CLAN_GIANT
};
