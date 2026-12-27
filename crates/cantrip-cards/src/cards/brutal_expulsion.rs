use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_DYING;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or both" (CR 700.2): each mode has its own target (CR 700.2c), done in printed order (CR 608.2c); one whose target is
/// gone by resolution is left alone, the other still doing its part (CR 608.2b).
static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_spell_or_permanent_to_hand, "Return target spell or creature to its owner's hand.")
        .targets(&[targets::SPELL_OR_CREATURE]),
    mode(
        effects::damage_target_exile_if_it_would_die::<2>,
        "Brutal Expulsion deals 2 damage to target creature or planeswalker. If that creature or planeswalker would die this turn, exile it instead.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If that creature or planeswalker would die this turn, exile it instead.")],
    ..oracle::BRUTAL_EXPULSION
};
