use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "When you control no enchantments, sacrifice this creature." (CR 603.8, 109.5): the state trigger. Flying comes from the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(statics::you_control_no_card_type::<{ CardType::Enchantment as u8 }, false>, effects::sacrifice_self,
        "When you control no enchantments, sacrifice this creature.")],
    ..oracle::TETHERED_GRIFFIN
};
