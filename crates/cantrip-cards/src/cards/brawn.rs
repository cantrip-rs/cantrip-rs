use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::statics::{have_trample, your_creatures_while_you_control_subtype};
use cantrip_oracle as oracle;

/// "As long as this card is in your graveyard and you control a Forest, creatures you control have trample." (CR 113.6b,
/// 611.3a): "Forest" is the land subtype as this card's text reads it (CR 612.2), on any permanent that has it. Trample on the
/// creature itself is the core keyword of its JSON.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_while_you_control_subtype::<{ sub(Subtype::Forest) }>,
        have_trample,
        "As long as this card is in your graveyard and you control a Forest, creatures you control have trample.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::BRAWN
};
