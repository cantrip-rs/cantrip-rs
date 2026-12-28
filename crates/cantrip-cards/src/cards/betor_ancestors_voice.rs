use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature card with mana value less than or equal to the amount of life you lost this turn from your graveyard" (CR
/// 115.1, 202.3, 119.3): the life lost is read from the history each time the target is judged, as it is chosen and again as
/// the ability resolves (CR 608.2b). Life gained takes nothing from it.
fn creature_card_in_your_graveyard_up_to_life_lost(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let lost = q.history().life_lost(asker.controller);
    targets::card_in_your_graveyard_with_mana_value_at_most(q, asker, t, &[CardType::Creature], lost)
}

/// "At the beginning of your end step, put a number of +1/+1 counters on up to one other target creature you control equal to
/// the amount of life you gained this turn. Return up to one target creature card ... from your graveyard to the battlefield."
/// The life gained is read as the ability resolves (CR 608.2h). Each target is chosen or not on its own, and one that is no
/// longer legal is left alone while the other is dealt with (CR 608.2b). Two sentences, the first done before the second.
fn counters_then_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let gained = g.history().life_gained(item.controller);
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_counters(creature, CounterKind::PlusOne, gained as i32);
    }
    g.end_sentence();
    if let Some(card) = targets::object(g, item, 1) {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        counters_then_return,
        "At the beginning of your end step, put a number of +1/+1 counters on up to one other target creature you control equal to the amount of life you gained this turn. Return up to one target creature card with mana value less than or equal to the amount of life you lost this turn from your graveyard to the battlefield.",
    )
    .targets(&[
        targets::OTHER_CREATURE_YOU_CONTROL.between(0, 1),
        up_to_one(creature_card_in_your_graveyard_up_to_life_lost),
    ])],
    ..oracle::BETOR_ANCESTORS_VOICE
};
