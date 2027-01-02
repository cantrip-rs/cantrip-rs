use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileWithAstralDrift",
    "exile the target creature?",
    "It returns under its owner's control at the beginning of the next end step",
    "Exile it",
    "Don't exile",
);

/// "Whenever you cycle this card or cycle another card while this enchantment is on the battlefield" (CR 702.29c, 113.6k): the
/// first condition functions wherever the cycled card winds up, the second only from the battlefield.
fn you_cycle_this_or_another_while_here(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Cycled { card, player } if player == me.controller && (card == me.source || q.obj(me.source).zone.is(ZoneKind::Battlefield)) => Fired::PLAIN,
        _ => None,
    }
}

/// "You may exile target creature. If you do, return that card to the battlefield under its owner's control at the beginning of
/// the next end step." (CR 608.2d, 603.7c, 400.7)
fn may_exile_it_until_the_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    delayed::exile_target_then_return_at_next_end_step_0(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::CYCLED, you_cycle_this_or_another_while_here).functions_in(WHERE_A_DISCARD_ENDS),
            may_exile_it_until_the_next_end_step,
            "Whenever you cycle this card or cycle another card while this enchantment is on the battlefield, you may exile target creature. If you do, return that card to the battlefield under its owner's control at the beginning of the next end step.",
        )
        .targets(&[targets::CREATURE]),
        triggers::cycling(mana("{2}{W}"), "Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)"),
    ],
    delayed: &[delayed_trigger(delayed::return_subject_to_battlefield, "Return that card to the battlefield under its owner's control at the beginning of the next end step.")],
    ..oracle::ASTRAL_DRIFT
};
