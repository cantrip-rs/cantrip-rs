use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{2}: This creature gets +1/+1 until end of turn. Any player may activate this ability" (CR 602.2, 611.2a): any player may
/// activate it, paying the cost; the controller of the ability is that player.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        effects::this_gets::<1, 1>,
        "{2}: This creature gets +1/+1 until end of turn. Any player may activate this ability.",
    )
    .any_player_may_activate()],
    ..oracle::FAN_FAVORITE
};
