use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, your_wolves_and_werewolves};
use cantrip_oracle as oracle;

/// The nightbound face, Village Reavers: "Wolves and Werewolves you control have haste." (CR 613.1f, layer 6, 702.10): a static
/// ability of the back face, Wolves and Werewolves under its controller's control, this creature among them. Nightbound and the
/// characteristics come from the card's JSON.
pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_wolves_and_werewolves,
        have_haste,
        "Wolves and Werewolves you control have haste.",
    )],
    ..oracle::VILLAGE_REAVERS
};

/// The daybound face, Village Watch: Haste and daybound are the core's, read from the card's JSON, so nothing is left to write.
pub static CARD: CardDef = CardDef {
    back: Some(&BACK),
    ..oracle::VILLAGE_WATCH
};
