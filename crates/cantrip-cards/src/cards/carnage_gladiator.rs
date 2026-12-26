use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate};
use cantrip_oracle as oracle;

/// "Whenever a creature blocks" (CR 509.3, 603.2): any creature's declared block, the blocker the subject.
fn a_creature_blocks(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, declared: true, .. } => Fired::about(Target::Object(*blocker)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BLOCKS, a_creature_blocks),
            effects::lose_life_subject_controller::<1>,
            "Whenever a creature blocks, that creature's controller loses 1 life.",
        ),
        ability(cost("{1}{B}{R}"), regenerate::this_effect, "{1}{B}{R}: Regenerate this creature."),
    ],
    ..oracle::CARNAGE_GLADIATOR
};
