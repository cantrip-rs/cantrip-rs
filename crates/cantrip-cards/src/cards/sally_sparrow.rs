use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Investigate" (CR 701.16a): one Clue for its controller.
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// "You may cast creature spells as though they had flash" (CR 702.8a, 601.3): `statics::creature_spells_you_cast`, shared with
/// Prophet of Kruphix.
///
/// "Whenever one or more other creatures you control leave the battlefield, investigate. This ability triggers only once each
/// turn." (CR 603.6c, 603.10a, 701.16a): every other creature of the controller's that leaves, dying or not, is a triggering
/// event, and only the first of the turn happens (`triggers_each_turn(1)`), so creatures that leave together are one trigger and
/// none later that turn is another. Sally's own leaving at the same time still sees the others, as its look-back does (the
/// 2023-10-13 ruling).
pub static CARD: CardDef = CardDef {
    flash_rules: &[statics::creature_spells_you_cast],
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_LEAVES,
        investigate,
        "Whenever one or more other creatures you control leave the battlefield, investigate. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::SALLY_SPARROW
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
