use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// Order: "Exile target attacking creature." (CR 701.13a, 506.4): an opponent's or your own attacking creature.
pub static ORDER: CardDef = CardDef { spell: spell(&[targets::ATTACKING_CREATURE], effects::exile_first_target), ..oracle::ORDER };

/// Chaos: "Creatures can't block this turn." (CR 509.1b).
pub static CHAOS: CardDef = CardDef {
    spell: spell(&[], lasting_rules::lasting_rule_this_turn),
    lasting_rules: &[LastingRule { text: "Creatures can't block this turn.", rule: LastingRuleKind::CantBlock, applies: lasting_rules::every_creature }],
    ..oracle::CHAOS
};

pub static CARD: CardDef = CardDef { split: Some((&ORDER, &CHAOS)), ..oracle::ORDER_CHAOS };

pub static EXTRA: &[&CardDef] = &[&ORDER, &CHAOS];
