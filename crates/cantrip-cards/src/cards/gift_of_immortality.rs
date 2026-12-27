use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Return that card to the battlefield under its owner's control. Return this card to the battlefield attached to that
/// creature at the beginning of the next end step." (CR 603.6c, 603.7, 400.7e): the card the creature became comes back, then
/// a delayed ability is set up about this Aura's card - found from the Aura as it left with the creature (CR 400.7f) - and
/// the creatures that returned, several when a merged permanent's cards did (CR 731.3c).
fn return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let aura = g.found_aura_after_enchanted_left(item.object, creature).first().map_or(Target::None, |&card| Target::Object(card));
    let returned = effects::return_what_it_became(g, creature, false, &[])?;
    g.end_sentence();
    g.delayed_trigger_with(
        DelayedWhen::Step { step: Step::End, on_turn_of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        aura,
        &returned,
    );
    Ok(())
}

/// "Return this card to the battlefield attached to that creature" (CR 303.4i): under the delayed ability's controller, and
/// only while the creature is still the object that returned; otherwise the card stays where it is (the ruling,
/// 2013-09-15). An Aura can't enchant two objects, so with several creatures its controller chooses which of those it could be
/// attached to (CR 303.4d, 303.4i).
fn return_this_attached(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = item.subject.object() else { return Ok(()) };
    let mut creatures = g.event_objects(item).to_vec();
    creatures.retain(|&creature| g.could_enter_attached(card, item.controller, creature));
    let chosen = choose::select(g, item.controller, item.object, Purpose::Attach, creatures, select::cards(select::exactly(1)))?;
    if let Some(&creature) = chosen.first() {
        g.put_onto_battlefield_attached(card, item.controller, creature)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
        return_that_card,
        "When enchanted creature dies, return that card to the battlefield under its owner's control. Return this card to the battlefield attached to that creature at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(return_this_attached, "Return this card to the battlefield attached to that creature.")],
    ..oracle::GIFT_OF_IMMORTALITY
};
