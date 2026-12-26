use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, enchanted_creature_cant_block, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2.")],
    block_rules: &[enchanted_creature_cant_block],
    ..oracle::COPPER_CARAPACE
};
