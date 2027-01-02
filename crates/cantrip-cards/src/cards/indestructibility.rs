use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// Enchant permanent; "Enchanted permanent has indestructible." (CR 303.4, 702.12b).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_indestructible, "Enchanted permanent has indestructible.")],
    ..oracle::INDESTRUCTIBILITY
};
