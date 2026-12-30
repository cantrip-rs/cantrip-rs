use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "Whenever Golden Argosy attacks, exile each creature that crewed it this turn" (CR 603.2, 701.13, 400.7): those that crewed it this turn
/// and are creatures on the battlefield now, each once though it crewed twice; one that has left is a new object and is not exiled, nor
/// returned later (the ruling). The return is the card's delayed ability 0 about the cards exiled (CR 603.7c), and a token ceases to exist
/// in exile (CR 111.7).
fn exile_each_creature_that_crewed_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut crewers: Vec<ObjectId> = g.history().crewed(item.object).filter(|&c| g.is_on_battlefield(c) && g.chars(c).is(CardType::Creature)).collect();
    crewers.sort_unstable();
    crewers.dedup();
    let exiled: Vec<ObjectId> = g.exile_all(&crewers).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect();
    delayed::at_next_end_step_about(g, item, 0, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            exile_each_creature_that_crewed_it,
            "Whenever Golden Argosy attacks, exile each creature that crewed it this turn. Return them to the battlefield tapped under their owner's control at the beginning of the next end step.",
        ),
        crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    delayed: &[delayed_trigger(delayed::return_exiled_tapped_to_battlefield, "Return them to the battlefield tapped under their owner's control.")],
    ..oracle::GOLDEN_ARGOSY
};
