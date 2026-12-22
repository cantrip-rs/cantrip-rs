use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Elf) }>,
        statics::plus_pt::<1, 1>,
        "Other Elves you control get +1/+1.",
    ),
    ],
    abilities: &[
        mana_ability(TAP, add_n(Mana::G, 3), "{T}: Add {G}{G}{G}."),
    ],
    ..oracle::CANOPY_TACTICIAN
};
