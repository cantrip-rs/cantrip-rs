use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, suspend, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{1}{U}"), "Suspend 4\u{2014}{1}{U}"),
        triggered(
            triggers::LAST_TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE,
            lasting_rules::lasting_rule_this_turn,
            "When the last time counter is removed from this card while it's exiled, creatures can't be blocked this turn.",
        ),
    ],
    lasting_rules: &[LastingRule { text: "Creatures can't be blocked this turn.", rule: LastingRuleKind::CantBeBlocked, applies: lasting_rules::every_creature }],
    suspend: Some(SuspendDef { count: 4, cost: mana("{1}{U}") }),
    ..oracle::VEILING_ODDITY
};
