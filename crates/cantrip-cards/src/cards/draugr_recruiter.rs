use cantrip_api::*;
use cantrip_mechanics::{boast, effects, targets};
use cantrip_oracle as oracle;

/// "Boast — {3}{B}: Return target creature card from your graveyard to your hand." (Activate only if this creature attacked this
/// turn and only once each turn.) The timing is `boast::ability`; the target is a creature card in your own graveyard.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {3}{B}: Return target creature card from your graveyard to your hand. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{3}{B}"),
        &[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD],
        effects::return_first_target_to_hand,
    )],
    ..oracle::DRAUGR_RECRUITER
};
