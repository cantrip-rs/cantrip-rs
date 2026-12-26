use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Of that player's choice" (CR 603.3d): the player dealt the damage chooses the target, among the permanents of the opponents of
    // this ability's controller, so one of their own if they are the only opponent.
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::destroy_first_target,
        "Whenever this creature deals combat damage to a player, destroy target nonland permanent of that player's choice that one of your opponents controls.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])
    .subject_chooses_targets()],
    ..oracle::BLADEGRIFF_PROTOTYPE
};
