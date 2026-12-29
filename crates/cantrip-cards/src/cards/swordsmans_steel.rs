use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{attach, effects, lands, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this Equipment enters, draw a card for each Equipment you control" (CR 121.1): this Equipment is one of them,
/// counted as the ability resolves.
fn draw_a_card_for_each_equipment_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = attach::equipment_controlled(g, item.controller).len() as u32;
    effects::draw(g, item, n)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, draw_a_card_for_each_equipment_you_control, "When this Equipment enters, draw a card for each Equipment you control."),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        lands::plus_per_subtype_you_control::<{ lands::sub(Subtype::Equipment) }, false, 2, 2>,
        "Equipped creature gets +2/+2 for each Equipment you control.",
    )],
    ..oracle::SWORDSMANS_STEEL
};
