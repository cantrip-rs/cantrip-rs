use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const REMOVE: Question = Question::new(
    "RemoveOilForCantBlock",
    "remove two oil counters from this creature so target creature can't block this turn?",
    "When you do, target creature can't block this turn",
    "Remove two oil counters",
    "Don't remove",
);

/// "Whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this
/// creature" (CR 700.4, 603.2): the creature or artifact was yours on the battlefield, and it is not this creature.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_types_you_control_dies::<{ triggers::types::CREATURE_OR_ARTIFACT }>),
            effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>,
            "Whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this creature.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, remove_counters(CounterKind::Oil, 2), &REMOVE),
            "Whenever this creature attacks, you may remove two oil counters from it. When you do, target creature can't block this turn.",
        ),
    ],
    delayed: &[delayed_trigger(effects::first_target_cant_block_this_turn, "When you do, target creature can't block this turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::FORGEHAMMER_CENTURION
};
