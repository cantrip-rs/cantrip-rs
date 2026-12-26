use cantrip_api::*;
use cantrip_mechanics::statics::{attached_creature_with_threshold, plus_pt};
use cantrip_mechanics::{attach::attached_object, targets};
use cantrip_oracle as oracle;

/// Threshold (CR 207.2c): "your graveyard" is that of the Aura's controller, whoever controls the creature.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, -2>, "Enchanted creature gets +2/-2."),
        static_ability(
            Layer::PtModify,
            attached_creature_with_threshold,
            plus_pt::<2, -2>,
            "Threshold \u{2014} Enchanted creature gets an additional +2/-2 as long as there are seven or more cards in your graveyard.",
        ),
    ],
    ..oracle::PATRIARCHS_DESIRE
};
