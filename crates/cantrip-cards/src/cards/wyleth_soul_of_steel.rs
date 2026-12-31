use cantrip_api::*;
use cantrip_mechanics::{attach, effects};
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Draw a card for each Aura and Equipment attached to it" (CR 121.1, 301.5, 303.4): counted as the ability resolves, whoever
/// controls them, or as Wyleth last was on the battlefield if it has left (CR 608.2h, the ruling).
fn draw_a_card_for_each_aura_and_equipment_attached_to_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = attach::auras_and_equipment_last_attached_to(g, item.object).len();
    effects::draw(g, item, count as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, draw_a_card_for_each_aura_and_equipment_attached_to_it, "Whenever Wyleth attacks, draw a card for each Aura and Equipment attached to it.")],
    ..oracle::WYLETH_SOUL_OF_STEEL
};
