use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::statics::have_flying;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying, "Equipped creature has flying."),
    ],
    abilities: &[
        equip(mana("{2}"), "Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    ..oracle::NEUROK_HOVERSAIL
};
