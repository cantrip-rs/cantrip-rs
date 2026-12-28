use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("ShrinkTarget", "have target creature get -1/-1 until end of turn?", "", "Get -1/-1", "Don't");

/// "When you cycle this card, you may have target creature get -1/-1" (CR 603.5, 702.29c): asked as it resolves; declining
/// changes nothing.
fn may_shrink_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    effects::target_creature_gets::<-1, -1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-4, -4>),
    abilities: &[
        triggers::cycling(mana("{1}{B}{B}"), "Cycling {1}{B}{B} ({1}{B}{B}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            may_shrink_target,
            "When you cycle this card, you may have target creature get -1/-1 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::DEATH_PULSE
};
