use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, plus_pt};
use cantrip_mechanics::{attach::attached_object, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+1 and has flying." (CR 604.1, 613.1f, 613.4c): one sentence in two layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(triggers::THIS_ENTERS, effects::draw_a_card, "When this Aura enters, draw a card.")],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying, "Enchanted creature gets +1/+1 and has flying."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1 and has flying.").continues(),
    ],
    ..oracle::CARTOUCHE_OF_KNOWLEDGE
};
