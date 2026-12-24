use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When this creature dies, each player sacrifices a creature of their choice." (CR 603.2, 701.21a): every player, in turn order
/// from the active player, chooses a creature they control; the chosen creatures are then sacrificed together (CR 101.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::each_player_sacrifices_creatures::<1>,
        "When this creature dies, each player sacrifices a creature of their choice.",
    )],
    ..oracle::ABYSSAL_GATEKEEPER
};
