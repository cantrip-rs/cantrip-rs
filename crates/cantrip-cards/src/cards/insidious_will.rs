use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

/// "Choose one — • Counter target spell. • You may choose new targets for target spell. • Copy target instant or sorcery spell. You
/// may choose new targets for the copy." (CR 700.2, 115.7d, 707.10c): one mode is chosen as it is cast; each mode has its own target,
/// and the copy mode can aim only at an instant or sorcery spell.
static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target, "Counter target spell.").targets(&[targets::SPELL]),
    mode(effects::choose_new_targets_for_first_target, "You may choose new targets for target spell.").targets(&[targets::SPELL]),
    mode(copy::copy_target_spell, "Copy target instant or sorcery spell. You may choose new targets for the copy.")
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::INSIDIOUS_WILL
};
