use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::target_player_discards_at_random::<1>,
        "{T}: Target player discards a card at random. Activate only during your turn.",
    )
    .targets(&[targets::PLAYER])
    .timing(Timing::OwnTurn)],
    ..oracle::GWENDLYN_DI_CORCI
};
