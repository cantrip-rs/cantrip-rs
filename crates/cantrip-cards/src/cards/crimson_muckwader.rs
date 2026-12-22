use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::regenerate;
use cantrip_mechanics::statics::itself_while_you_control_a;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            itself_while_you_control_a::<{ lands::sub(Subtype::Swamp) }>,
            plus_pt::<1, 1>,
            "This creature gets +1/+1 as long as you control a Swamp.",
        ),
    ],
    abilities: &[
        ability(cost("{2}{B}"), regenerate::this_effect, "{2}{B}: Regenerate this creature."),
    ],
    ..oracle::CRIMSON_MUCKWADER
};
