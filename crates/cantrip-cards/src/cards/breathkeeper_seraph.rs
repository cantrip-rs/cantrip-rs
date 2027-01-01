use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{delayed, effects, soulbond, statics};
use cantrip_oracle as oracle;

/// "When this creature dies, you may return it ... at the beginning of your next upkeep" (CR 603.7, 603.10a): sets up the
/// delayed return about the cards the creature became in the graveyard (CR 400.7, 603.7c), every card of a merged one (CR
/// 731.3c), for the first upkeep of this ability's controller that has not begun yet (CR 603.7e: "your" is that player). A
/// token has ceased to exist (CR 111.7) and finds nothing, so nothing is set up.
fn at_your_next_upkeep_about_what_it_became(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.found_all_after_move(item.object);
    if !cards.is_empty() {
        g.delayed_trigger_about(
            DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(item.controller) },
            item.object,
            item.controller,
            AbilityRef::delayed(item.ability.card, 1),
            &cards,
        );
    }
    Ok(())
}

/// "You may return it to the battlefield under its owner's control" (CR 603.7c, 400.7): asked of the delayed ability's
/// controller as it resolves, only while a card it carries is still the card it was in the graveyard; on a yes each such card
/// returns under its owner's control (`delayed::return_subject_to_battlefield`).
fn may_return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let entering: Vec<(ObjectId, PlayerId)> = g.event_objects(item).iter().map(|&card| (card, g.obj(card).owner)).collect();
    if effects::ask_may_enter(g, item.controller, item.object, &entering, Purpose::Optional)? {
        delayed::return_subject_to_battlefield(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its pairing, made when either creature enters. Flying is printed, a keyword of the card.
    abilities: &soulbond::SOULBOND,
    // Delayed ability 0 is the one each creature of the pair has (CR 613.1f, 113.6), which triggers on that creature's death
    // as it last existed, while it still had the ability (CR 603.10a). Delayed ability 1 is the return it sets up (CR 603.7).
    delayed: &[
        triggered(
            THIS_DIES,
            at_your_next_upkeep_about_what_it_became,
            "When this creature dies, you may return it to the battlefield under its owner's control at the beginning of your next upkeep.",
        ),
        delayed_trigger(may_return_it, "You may return it to the battlefield under its owner's control at the beginning of your next upkeep."),
    ],
    // "As long as Breathkeeper Seraph is paired with another creature, each of those creatures has ..." (CR 702.95b pairs them;
    // CR 613.1f, layer 6).
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::grant_delayed_ability,
        "As long as Breathkeeper Seraph is paired with another creature, each of those creatures has \"When this creature dies, you may return it to the battlefield under its owner's control at the beginning of your next upkeep.\"",
    )],
    ..oracle::BREATHKEEPER_SERAPH
};
