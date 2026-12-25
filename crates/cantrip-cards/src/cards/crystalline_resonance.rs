use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

const BECOME_COPY: Question = Question::new("Copy", "become a copy of that permanent until your next turn?", "It keeps this ability", "Become a copy", "Keep current form");

/// "Become a copy of another target permanent until your next turn, except it has this ability" (CR 707.2, 707.9a, 611.2a). It gets
/// no counters and is not attached to anything, so a copy of a planeswalker or of an Aura is put into the graveyard (CR 704.5i,
/// 704.5m).
fn may_become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exception = |copied: Copiable| copied.with_ability(item.ability);
    copy::this_may_become_a_copy_of_target(g, item, exception, Duration::UntilNextTurnOf(item.controller), &BECOME_COPY).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CYCLE_A_CARD,
        may_become_a_copy,
        "Whenever you cycle a card, you may have this enchantment become a copy of another target permanent until your next turn, except it has this ability.",
    )
    .targets(&[targets::OTHER_PERMANENT])],
    ..oracle::CRYSTALLINE_RESONANCE
};
