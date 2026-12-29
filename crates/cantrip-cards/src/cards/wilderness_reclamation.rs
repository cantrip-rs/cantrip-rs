use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, untap all lands you control." (CR 513.1, 701.26b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_END_STEP, effects::untap_all_lands_you_control, "At the beginning of your end step, untap all lands you control.")],
    ..oracle::WILDERNESS_RECLAMATION
};
