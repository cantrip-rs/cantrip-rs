use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::have_flying;
use cantrip_mechanics::statics::your_of_subtype;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    statics: &[
        static_ability(
        Layer::Ability,
        your_of_subtype::<{ lands::sub(Subtype::Vehicle) }>,
        have_flying,
        "Vehicles you control have flying.",
    ),
    ],
    ..oracle::AERONAUT_ADMIRAL
};
