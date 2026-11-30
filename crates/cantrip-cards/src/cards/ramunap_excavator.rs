use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "You may play lands from your graveyard" (CR 305.1): each still uses a land play (CR 305.2), at the usual times (the rulings).
    play_rules: &[PlayRule::LandsFromGraveyard],
    ..oracle::RAMUNAP_EXCAVATOR
};
