use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile it and choose target creature an opponent controls. When that creature leaves the battlefield, return this card from exile
/// to the battlefield under its owner's control." (CR 603.7): the card Lucius became in the graveyard is exiled, if it is still there
/// (CR 400.7e). The delayed ability has no end of its own; it carries the exiled card beside the creature it watches, and
/// a card in exile never leaves the battlefield, so only the creature triggers it. A creature gone before this resolves is an illegal
/// target, and then nothing happens and Lucius stays in the graveyard (CR 608.2b, the ruling).
fn exile_it_and_watch_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mut about = vec![creature];
    about.extend(effects::exile_what_it_became(g, item.object));
    g.end_sentence();
    g.delayed_trigger_about(DelayedWhen::AnyOfObjectsLeaves, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), &about);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_it_and_watch_the_target,
        "Armour of Shrieking Souls — When Lucius the Eternal dies, exile it and choose target creature an opponent controls. When that creature leaves the battlefield, return this card from exile to the battlefield under its owner's control.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    delayed: &[delayed_trigger(
        delayed::return_exiled_to_battlefield,
        "When that creature leaves the battlefield, return this card from exile to the battlefield under its owner's control.",
    )],
    ..oracle::LUCIUS_THE_ETERNAL
};
