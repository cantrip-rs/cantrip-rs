use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{B}, {T}: Target player discards a card. Activate only as a sorcery." (CR 602.5d, 701.9a): only in a main phase of
/// its controller's turn with an empty stack, so not in combat.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(TAP),
        effects::target_player_discards::<1>,
        "{2}{B}, {T}: Target player discards a card. Activate only as a sorcery.",
    )
    .targets(&[targets::PLAYER])
    .sorcery_speed()],
    ..oracle::CAT_BURGLAR
};
