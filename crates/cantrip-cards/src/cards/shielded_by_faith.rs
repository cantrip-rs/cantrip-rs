use cantrip_api::*;
use cantrip_mechanics::{attach, statics::have_indestructible, targets, triggers};
use cantrip_oracle as oracle;

/// "You may attach this Aura to that creature." (CR 701.3a): the entering creature is the trigger's subject. It is always another
/// creature: an Aura that would be a creature can enchant nothing, so it never enters (CR 303.4d, 303.4g).
fn may_attach_to_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    attach::may_attach_to(g, item.controller, item.object, creature, Purpose::Attach)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::ANOTHER_CREATURE_ENTERS, may_attach_to_it, "Whenever a creature enters, you may attach this Aura to that creature.")],
    statics: &[static_ability(Layer::Ability, attach::attached_object, have_indestructible, "Enchanted creature has indestructible.")],
    ..oracle::SHIELDED_BY_FAITH
};
