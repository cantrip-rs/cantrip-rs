use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The nightbound face's combat trigger: "At the beginning of combat on your turn, put two +1/+1 counters on each creature
/// you control." (CR 122.1). The counters go on the creatures this player controls as it resolves, this creature included.
fn two_counters_on_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 2);
    Ok(())
}

/// The nightbound face, Hollowhenge Huntmaster: "Other permanents you control have hexproof." (CR 613.1f, layer 6): a static on
/// the other permanents you control, not on this creature. This creature's own hexproof and nightbound come from the JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(triggers::BEGINNING_OF_YOUR_COMBAT, two_counters_on_each_creature, "At the beginning of combat on your turn, put two +1/+1 counters on each creature you control.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_permanents_you_control,
        statics::have_hexproof,
        "Other permanents you control have hexproof.",
    )],
    ..oracle::HOLLOWHENGE_HUNTMASTER
};

/// The daybound face: "At the beginning of combat on your turn, put two +1/+1 counters on another target creature you control."
/// Hexproof and daybound come from the card's JSON. The helper is the one that checks the target is still legal on resolution.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::two_plus_one_counters_on_target,
        "At the beginning of combat on your turn, put two +1/+1 counters on another target creature you control.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    back: Some(&BACK),
    ..oracle::AVABRUCK_CARETAKER
};
