use cantrip_api::*;
use cantrip_mechanics::combat::all_creatures_block_if_able;
use cantrip_mechanics::statics::{all_creatures, attacks_each_combat_if_able};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, all_creatures, attacks_each_combat_if_able, "All creatures attack each combat if able.")],
    blocks_each_combat: &[all_creatures_block_if_able],
    ..oracle::GRAND_MELEE
};
