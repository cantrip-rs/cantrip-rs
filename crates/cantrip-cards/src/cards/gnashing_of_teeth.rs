use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_DYING;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Mode 1: "Target creature gets -5/-5 until end of turn. If that creature would die this turn, exile it instead." is
/// `effects::target_creature_gets_and_exile_if_it_would_die`, shared with Bleed Dry and Ob Nixilis's Cruelty.
static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets_and_exile_if_it_would_die::<-5, -5>, "Target creature gets -5/-5 until end of turn. If that creature would die this turn, exile it instead.")
        .targets(&[targets::CREATURE]),
    mode(effects::creatures_target_player_controls_get::<0, -1, -1>, "Creatures target player controls get -1/-1 until end of turn.").targets(&[targets::PLAYER]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If that creature would die this turn, exile it instead.")],
    ..oracle::GNASHING_OF_TEETH
};
