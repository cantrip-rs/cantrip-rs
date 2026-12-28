use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw three cards. If you control no artifacts, discard a card" (CR 121.1, 701.9a): the controller draws three, then discards a card
/// if they control no artifact as it resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::draw_n_then_discard_a_card_if_you_control_no_artifacts::<3>),
    ..oracle::TEZZERETS_AMBITION
};
