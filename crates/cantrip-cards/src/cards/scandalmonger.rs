use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}: Target player discards a card. Any player may activate this ability but only as a sorcery." (CR 602.2, 602.5d, 701.9a):
/// whoever activates it pays its cost, during a main phase of their own turn with the stack empty.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        effects::target_player_discards::<1>,
        "{2}: Target player discards a card. Any player may activate this ability but only as a sorcery.",
    )
    .targets(&[targets::PLAYER])
    .sorcery_speed()
    .any_player_may_activate()],
    ..oracle::SCANDALMONGER
};
