use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::plus_pt, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this Aura enters, draw a card." (CR 603.6a) and "Enchanted creature gets +1/+1." (CR 613.4c).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, effects::draw_a_card, "When this Aura enters, draw a card.")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1.")],
    ..oracle::SCAVENGED_WEAPONRY
};
