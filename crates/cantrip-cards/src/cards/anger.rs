use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::statics::{have_haste, your_creatures_while_you_control_subtype};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_while_you_control_subtype::<{ sub(Subtype::Mountain) }>,
        have_haste,
        "As long as this card is in your graveyard and you control a Mountain, creatures you control have haste.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::ANGER
};
