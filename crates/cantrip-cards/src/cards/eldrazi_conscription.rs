use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::{grant_delayed_ability, have_trample, plus_pt};
use cantrip_mechanics::{targets, triggers::annihilator};
use cantrip_oracle as oracle;

const STATIC_TEXT: &str = "Enchanted creature gets +10/+10 and has trample and annihilator 2.";

/// "Enchanted creature gets +10/+10 and has trample and annihilator 2" (CR 303.4b, 702.19, 702.86): one ability applied in layers 6
/// and 7c (CR 613.1f, 613.4c), the bonus continuing the abilities' part. The annihilator is the creature's own (the card's delayed
/// ability 0), so its controller controls the trigger.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[annihilator::<2>("Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)")],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_trample, STATIC_TEXT),
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, STATIC_TEXT),
        static_ability(Layer::PtModify, attached_object, plus_pt::<10, 10>, STATIC_TEXT).continues(),
    ],
    ..oracle::ELDRAZI_CONSCRIPTION
};
