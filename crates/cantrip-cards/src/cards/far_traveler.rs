use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_target_0, statics, triggers};
use cantrip_oracle as oracle;

/// "Up to one target tapped creature you control" (CR 115.1, 109.5), "you" the controller of the creature that has the ability.
fn tapped_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.controller(id) == asker.controller && q.obj(id).tapped && q.chars(id).is(CardType::Creature))
}

/// "Commander creatures you own have 'At the beginning of your end step, exile up to one target tapped creature you control, then
/// return it to the battlefield under its owner's control.'" (CR 613.1f, 701.13): the creature comes back as a new object, and a
/// token does not come back (the card's ruling).
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::YOUR_END_STEP,
        exile_and_return_target_0,
        "At the beginning of your end step, exile up to one target tapped creature you control, then return it to the battlefield under its owner's control.",
    )
    .targets(&[target(tapped_creature_you_control).between(0, 1)])],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"At the beginning of your end step, exile up to one target tapped creature you control, then return it to the battlefield under its owner's control.\"",
    )],
    ..oracle::FAR_TRAVELER
};
