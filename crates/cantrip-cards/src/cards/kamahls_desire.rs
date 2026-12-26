use cantrip_api::*;
use cantrip_mechanics::statics::{attached_creature_with_threshold, have_first_strike, plus_pt};
use cantrip_mechanics::{attach::attached_object, targets};
use cantrip_oracle as oracle;

/// Threshold (CR 207.2c): "your graveyard" is that of the Aura's controller, whoever controls the creature.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, have_first_strike, "Enchanted creature has first strike."),
        static_ability(
            Layer::PtModify,
            attached_creature_with_threshold,
            plus_pt::<3, 0>,
            "Threshold \u{2014} Enchanted creature gets +3/+0 as long as there are seven or more cards in your graveyard.",
        ),
    ],
    ..oracle::KAMAHLS_DESIRE
};
