use cantrip_api::*;
use cantrip_mechanics::{card_types, effects};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes the target of a spell or ability" (CR 603.2): the subject is the player who controls the
/// spell or ability that targeted it, the player "that spell or ability's controller" names.
fn this_becomes_the_target_by_its_controller(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(id), controller, .. } if *id == source => Fired::about(Target::Player(*controller)),
        _ => None,
    }
}

const THIS_BECOMES_THE_TARGET_BY_ITS_CONTROLLER: Trigger = when(EventMask::BECAME_TARGET, this_becomes_the_target_by_its_controller);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_BECOMES_THE_TARGET_BY_ITS_CONTROLLER,
        effects::that_player_sacrifices::<{ card_types(&[CardType::Land]) }>,
        "Whenever this creature becomes the target of a spell or ability, that spell or ability's controller sacrifices a land of their choice.",
    )],
    ..oracle::LAVA_RUNNER
};
