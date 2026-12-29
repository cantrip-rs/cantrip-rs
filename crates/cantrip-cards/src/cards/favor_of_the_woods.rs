use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature blocks" (CR 509.1, 603.2): the enchanted creature, declared as a blocker, is the event's subject.
fn enchanted_creature_blocks(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker: creature, declared: true, .. } if q.attached_to(source) == Some(*creature) => {
            Fired::about(Target::Object(*creature))
        }
        _ => None,
    }
}

/// "Whenever enchanted creature blocks, you gain 3 life." (CR 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BLOCKS, enchanted_creature_blocks),
        effects::gain_life_amount::<3>,
        "Whenever enchanted creature blocks, you gain 3 life.",
    )],
    enchant: Some(targets::CREATURE),
    ..oracle::FAVOR_OF_THE_WOODS
};
