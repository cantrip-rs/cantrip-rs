use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player gains control of target permanent you control." (CR 108.4, 611.2a): any player, you among them, and the permanent,
/// both chosen as the spell is cast. If either is no longer legal nothing changes hands (CR 608.2b). The player cannot refuse.
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            targets::PLAYER.labelled("Player who gains control of the permanent"),
            target(targets::permanent_you_control_filter).labelled("Permanent you control for that player to gain control of"),
        ],
        effects::target_opponent_gains_control_of_target,
    ),
    ..oracle::DONATE
};
