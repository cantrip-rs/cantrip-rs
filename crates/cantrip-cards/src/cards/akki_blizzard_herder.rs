use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "When this creature dies, each player sacrifices a land of their choice" (CR 603.2, 701.21a, 101.4): every player, in turn order
/// from the active player, chooses a land they control, and the chosen lands are sacrificed together.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::each_player_sacrifices_lands::<1>,
        "When this creature dies, each player sacrifices a land of their choice.",
    )],
    ..oracle::AKKI_BLIZZARD_HERDER
};
