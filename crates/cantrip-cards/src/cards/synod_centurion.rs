use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "When you control no other artifacts, sacrifice this creature." (CR 603.8, 109.5): the state trigger. The Centurion is itself
/// an artifact, so "other" leaves it out of the count.
pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(statics::you_control_no_card_type::<{ CardType::Artifact as u8 }, true>, effects::sacrifice_self,
        "When you control no other artifacts, sacrifice this creature.")],
    ..oracle::SYNOD_CENTURION
};
