use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, raid, triggers};
use cantrip_oracle as oracle;

/// Two sentences, two delayed abilities (CR 603.7b, the ruling): number 0 always, and "if you attacked this turn", read as the spell
/// resolves (CR 508.1, 608.2c), number 1. Both wait for the same next instant or sorcery spell, so each makes its own copy of it.
fn copy_the_next_and_again_with_raid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::next_this_turn(g, item, 0, item.object);
    g.end_sentence();
    if raid::you_attacked_this_turn(g, &g.item_asker(item, item.controller)) {
        delayed::next_this_turn(g, item, 1, item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], copy_the_next_and_again_with_raid),
    delayed: &[
        copy::COPY_THE_NEXT_INSTANT_OR_SORCERY_YOU_CAST,
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            copy::copy_the_cast_spell,
            "when you next cast an instant or sorcery spell this turn, copy that spell an additional time. You may choose new targets for the copy.",
        ),
    ],
    ..oracle::HOWL_OF_THE_HORDE
};
