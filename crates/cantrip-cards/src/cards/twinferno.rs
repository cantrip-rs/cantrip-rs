use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When you cast your next instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy" (CR 603.7b,
/// 707.10c): the delayed ability number 0 the first mode sets up, worded as printed on this card.
const COPY_THE_NEXT: AbilityDef = triggered(
    when_asked(EventMask::SPELL_CAST, triggers::you_cast_instant_or_sorcery),
    copy::copy_the_cast_spell,
    "When you cast your next instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.",
);

/// "Choose one — • When you cast your next instant or sorcery spell this turn, copy that spell. You may choose new targets for the
/// copy. • Target creature you control gains double strike until end of turn." (CR 603.7b, 707.10c, 702.4, 700.2): the first mode
/// sets up the delayed copy of the next instant or sorcery its controller casts this turn; the second gives double strike to one
/// creature the caster controls, until end of turn (CR 611.2a).
static MODAL: ModalDef = modes(&[
    mode(delayed::watch_for_the_next::<0>, "When you cast your next instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy."),
    mode(effects::target_gains_double_strike, "Target creature you control gains double strike until end of turn.")
        .targets(&[targets::CREATURE_YOU_CONTROL]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    delayed: &[COPY_THE_NEXT],
    ..oracle::TWINFERNO
};
