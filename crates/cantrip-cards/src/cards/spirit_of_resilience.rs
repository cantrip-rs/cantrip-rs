use cantrip_api::*;
use cantrip_mechanics::{choose, copy, effects, select, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on this creature, then you may have this creature become a copy of an artifact or creature card from among those
/// cards until end of turn" (CR 707.2, 608.2c): the cards of the one departure, each as it last was in the graveyard (CR 608.2h),
/// wherever it is now. Declining is choosing none.
fn grow_then_may_become_a_card_that_left(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    if !g.is_on_battlefield(item.object) {
        return Ok(());
    }
    let is_one = |card: ObjectId| g.chars(card).is(CardType::Artifact) || g.chars(card).is(CardType::Creature);
    let cards: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|&card| is_one(card)).collect();
    let rule = select::cards(select::up_to(1)).with(select::ARTIFACT_OR_CREATURE).called("artifact or creature");
    if let Some(&card) = choose::select(g, item.controller, item.object, Purpose::CopyWhich, cards, rule)?.first() {
        copy::this_becomes_a_copy_of(g, item, card, |copied| copied, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CARDS_LEAVE_YOUR_GRAVEYARD,
        grow_then_may_become_a_card_that_left,
        "Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature, then you may have this creature become a copy of an artifact or creature card from among those cards until end of turn.",
    )
    .once_per_batch()],
    ..oracle::SPIRIT_OF_RESILIENCE
};
