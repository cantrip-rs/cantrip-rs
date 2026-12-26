use cantrip_api::*;
use cantrip_mechanics::{prevention, targets, triggers};
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt by target creature this turn." (CR 615.1a): only the combat damage that
/// creature would deal this turn is prevented, not its other damage nor the damage dealt to it.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], prevention::all_combat_damage_dealt_by_target_this_turn),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    granted_preventions: &[GrantedPreventionDef {
        text: "Prevent all combat damage that would be dealt by target creature this turn.",
        ..prevention::COMBAT_DAMAGE_DEALT_BY
    }],
    ..oracle::FEND_OFF
};
