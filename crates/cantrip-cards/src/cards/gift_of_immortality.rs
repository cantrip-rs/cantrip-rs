use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers};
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

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
        return_that_card,
        "When enchanted creature dies, return that card to the battlefield under its owner's control. Return this card to the battlefield attached to that creature at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(attach::return_this_card_attached_to_those_creatures, "Return this card to the battlefield attached to that creature.")],
    ..oracle::GIFT_OF_IMMORTALITY
};
