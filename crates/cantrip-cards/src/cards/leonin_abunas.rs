use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
        Layer::Ability,
        statics::your_artifacts,
        statics::have_hexproof,
        "Artifacts you control have hexproof. (They can't be the targets of spells or abilities your opponents control.)",
    ),
    ],
    ..oracle::LEONIN_ABUNAS
};
