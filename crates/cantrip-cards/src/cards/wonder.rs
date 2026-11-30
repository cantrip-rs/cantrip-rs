use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::statics::{have_flying, your_creatures_while_you_control_subtype};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_while_you_control_subtype::<{ sub(Subtype::Island) }>,
        have_flying,
        "As long as this card is in your graveyard and you control an Island, creatures you control have flying.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::WONDER
};
