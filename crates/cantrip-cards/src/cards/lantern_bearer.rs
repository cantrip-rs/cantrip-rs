use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::statics::{have_flying, plus_pt};
use cantrip_mechanics::{disturb, targets};
use cantrip_oracle as oracle;

/// The one sentence of the Aura, of which layer 7c has the first half (CR 613.4c) and layer 6 the second (CR 613.1f).
const LIFT: &str = "Enchanted creature gets +1/+1 and has flying.";

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, LIFT),
        static_ability(Layer::Ability, attached_object, have_flying, LIFT),
    ],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::LANTERNS_LIFT
};

pub static CARD: CardDef = CardDef {
    ways: &[disturb::way(cost("{2}{U}"), "Disturb {2}{U}")],
    back: Some(&BACK),
    ..oracle::LANTERN_BEARER
};
