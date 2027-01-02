use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature blocks or becomes blocked" (CR 509.3a, 509.1h): the enchanted creature, declared as a blocker or
/// becoming blocked, is the event's subject. Blocking and becoming blocked are one event mask (Chub Toad's trigger uses it too).
fn enchanted_creature_blocks_or_becomes_blocked(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let creature = q.attached_to(source)?;
    match *event {
        Event::BecameBlocked { attacker, .. } if attacker == creature => Fired::about(Target::Object(creature)),
        _ => triggers::this_blocks(q, creature, event),
    }
}

/// "Whenever enchanted creature blocks or becomes blocked, it gets +0/+3 until end of turn and you gain 1 life" (CR 611.2a,
/// 613.4c, 119.3): "it" is the enchanted creature, the trigger's subject, which gets the bonus from this Aura as the source (not
/// `this_gets`, which pumps the source itself). The Aura's controller gains the life.
fn enchanted_creature_gets_zero_three_and_you_gain_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    cantrip_mechanics::pump(g, item.object, creature, 0, 3);
    effects::gain_life(g, item, 1)
}

/// "Whenever enchanted creature blocks or becomes blocked, it gets +0/+3 until end of turn and you gain 1 life."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BLOCKS, enchanted_creature_blocks_or_becomes_blocked),
        enchanted_creature_gets_zero_three_and_you_gain_one,
        "Whenever enchanted creature blocks or becomes blocked, it gets +0/+3 until end of turn and you gain 1 life.",
    )],
    enchant: Some(targets::CREATURE),
    ..oracle::GIFT_OF_THE_WOODS
};
