use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Put a +1/+1 counter on each tapped creature you control, then untap them" (CR 608.2c, 701.26b): the tapped creatures its
/// controller has as the ability resolves get the counters together, and then those same creatures untap together.
fn counters_on_tapped_creatures_then_untap_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.obj(id).tapped && g.chars(id).is(CardType::Creature)).collect();
    effects::counters_on_each(g, &tapped, CounterKind::PlusOne, 1);
    g.untap_together(&tapped);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        counters_on_tapped_creatures_then_untap_them,
        "At the beginning of your end step, if a permanent you controlled left the battlefield this turn, put a +1/+1 counter on each tapped creature you control, then untap them.",
    )
    .condition(history::disappear)],
    ..oracle::LULU_LOYAL_HOLLYPHANT
};
