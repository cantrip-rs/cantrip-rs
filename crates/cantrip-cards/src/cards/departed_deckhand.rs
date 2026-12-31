use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature can't be blocked except by Spirits" (CR 509.1b) as a `CardDef::block_rules` entry: only a Spirit, read through the
/// source's own text (CR 612), may block it.
fn cant_be_blocked_except_by_spirits(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || q.chars(blocker).has_subtype(q.words(source).subtype(Subtype::Spirit))
}

/// "... can't be blocked this turn except by Spirits" on the creature it lasts on (CR 509.1b). The rule is
/// told only the creature it is on, not the Deckhand, so a change to the Deckhand's text doesn't reach it.
fn except_by_spirits(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    on != attacker || q.chars(blocker).has_subtype(Subtype::Spirit)
}

/// The `LastingBlockRule` of `except_by_spirits`.
const EXCEPT_BY_SPIRITS: LastingBlockRule = LastingBlockRule { text: "Can't be blocked this turn except by Spirits", allows: except_by_spirits };

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature becomes the target of a spell, sacrifice it." (CR 603.1).
        triggered(when(EventMask::BECAME_TARGET, triggers::this_becomes_the_target_of_a_spell), effects::sacrifice_self, "When this creature becomes the target of a spell, sacrifice it."),
        // "{3}{U}: Another target creature you control can't be blocked this turn except by Spirits." (CR 602.2, 509.1b).
        ability(cost("{3}{U}"), combat::target_creature_gets_its_block_rule_this_turn, "{3}{U}: Another target creature you control can't be blocked this turn except by Spirits.")
            .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    block_rules: &[cant_be_blocked_except_by_spirits],
    lasting_block_rules: &[EXCEPT_BY_SPIRITS],
    ..oracle::DEPARTED_DECKHAND
};
