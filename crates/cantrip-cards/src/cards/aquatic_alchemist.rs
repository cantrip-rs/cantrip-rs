use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// The Adventure (CR 716): "Put target instant or sorcery card from your graveyard on top of your library" (CR 401.4), only if the
/// card is still a legal target as the spell resolves (CR 608.2b); the Adventure's own exile is the spell's last step (CR 716.3d).
pub static BUBBLE_UP: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD], effects::put_first_target_on_top_of_library),
    ..oracle::BUBBLE_UP
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_FIRST_INSTANT_OR_SORCERY,
        effects::this_gets::<2, 0>,
        "Whenever you cast your first instant or sorcery spell each turn, this creature gets +2/+0 until end of turn.",
    )],
    adventure: Some(&BUBBLE_UP),
    ..oracle::AQUATIC_ALCHEMIST
};

pub static EXTRA: &[&CardDef] = &[&BUBBLE_UP];
