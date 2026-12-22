use cantrip_api::*;
use cantrip_mechanics::attach::{self, attached_object, equip};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "You may attach this Equipment to it" (CR 701.3a): the entering creature is the trigger's subject. An Equipment already
/// attached elsewhere moves to it (CR 701.3c).
fn may_attach_to_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    attach::may_attach_to(g, item.controller, item.object, creature, Purpose::Attach)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_with_mana_value_at_least::<5>),
            may_attach_to_it,
            "Whenever a creature you control with mana value 5 or greater enters, you may attach this Equipment to it.",
        ),
        equip(mana("{5}"), "Equip {5}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, cantrip_mechanics::statics::plus_pt::<4, 4>, "Equipped creature gets +4/+4.")],
    ..oracle::DOC_OCKS_TENTACLES
};
