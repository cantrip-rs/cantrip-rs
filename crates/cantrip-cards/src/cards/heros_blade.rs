use cantrip_api::*;
use cantrip_mechanics::attach::{self, attached_object, equip};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "You may attach this Equipment to it" (CR 701.3a): the entering creature is the trigger's subject.
fn may_attach_to_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    attach::may_attach_to(g, item.controller, item.object, creature, Purpose::Attach)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::LEGENDARY_CREATURE_YOU_CONTROL_ENTERS,
            may_attach_to_it,
            "Whenever a legendary creature you control enters, you may attach this Equipment to it.",
        ),
        equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, cantrip_mechanics::statics::plus_pt::<3, 2>, "Equipped creature gets +3/+2.")],
    ..oracle::HEROS_BLADE
};
