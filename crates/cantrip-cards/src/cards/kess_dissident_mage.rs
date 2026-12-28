use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, replacements};
use cantrip_oracle as oracle;

/// Flying is a core keyword. "Once during each of your turns, you may cast an instant or sorcery spell from your graveyard" (CR
/// 601.3, 604.1): by either half of a split card it covers. "If a spell cast this way would be put into your graveyard, exile
/// it instead" (CR 614.1a) is about that spell alone (`GrantedWay::spell_replacement`), so a spell cast by another permission
/// (flashback, aftermath) goes where it would.
pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay {
        text: "Once during each of your turns, you may cast an instant or sorcery spell from your graveyard.",
        cost: cast_from_your_graveyard::instant_or_sorcery_once_during_your_turn,
        permission: true,
        spell_replacement: Some(0),
        ..GrantedWay::CAST
    }],
    granted_replacements: &[granted_replacement(ReplacementKind::ZoneChange, replacements::cast_spell_would_go_to_your_graveyard, replacements::exile_instead_apply_granted, "exile it instead of putting it into your graveyard")
        .text("If a spell cast this way would be put into your graveyard, exile it instead.")],
    ..oracle::KESS_DISSIDENT_MAGE
};
