use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0."),
    ],
    abilities: &[
        equip(ManaCost::ZERO, "Equip {0} ({0}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    ..oracle::SHUKO
};
