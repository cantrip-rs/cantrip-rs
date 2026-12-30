use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a historic spell, target player mills two cards. (Artifacts, legendaries, and Sagas are historic.)"
/// A cast trigger (CR 603.2): it goes on the stack above the spell and resolves first. The target is chosen as it is put
/// on the stack (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_historic_spell),
        effects::target_player_mills::<2>,
        "Whenever you cast a historic spell, target player mills two cards. (Artifacts, legendaries, and Sagas are historic.)",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::DILIGENT_EXCAVATOR
};
