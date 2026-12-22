use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(life(2), effects::return_this_to_hand, "Pay 2 life: Return this permanent to its owner's hand.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"Pay 2 life: Return this permanent to its owner's hand.\"",
    )],
    ..oracle::HIBERNATION_SLIVER
};
