use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target legendary creature" (CR 115.1, 205.4a): a creature on the battlefield, whoever controls it, that is legendary
/// as the layers give it now, other than this Vehicle.
fn another_legendary_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if id != asker.source && q.chars(id).supertypes.legendary)
}

/// "Whenever Bessie attacks, another target legendary creature can't be blocked this turn" (CR 603.2, 509.1b). Haste is printed
/// on the card. Crew 2 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::target_creature_cant_be_blocked_this_turn,
            "Whenever Bessie attacks, another target legendary creature can't be blocked this turn.",
        )
        .targets(&[target(another_legendary_creature)]),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::BESSIE_THE_DOCTORS_ROADSTER
};
