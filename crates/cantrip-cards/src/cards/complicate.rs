use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CounterUnlessPays", "counter that spell unless its controller pays {1}?", "", "Counter it", "Don't");

/// "When you cycle this card, you may counter target spell unless its controller pays {1}" (CR 603.5, 702.29c): asked as it
/// resolves; declining counters nothing.
fn may_counter_unless_pays_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    effects::counter_first_target_unless_pays::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target_unless_pays::<3>),
    abilities: &[
        triggers::cycling(mana("{2}{U}"), "Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            may_counter_unless_pays_one,
            "When you cycle this card, you may counter target spell unless its controller pays {1}.",
        )
        .targets(&[targets::SPELL]),
    ],
    ..oracle::COMPLICATE
};
