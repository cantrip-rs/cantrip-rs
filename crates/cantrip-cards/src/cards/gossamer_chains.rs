use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        RETURN_THIS,
        prevention::all_combat_damage_dealt_by_target_this_turn,
        "Return this enchantment to its owner's hand: Prevent all combat damage that would be dealt by target unblocked creature this turn.",
    )
    .targets(&[targets::UNBLOCKED_CREATURE])],
    granted_preventions: &[GrantedPreventionDef {
        text: "Prevent all combat damage that would be dealt by target unblocked creature this turn.",
        ..prevention::COMBAT_DAMAGE_DEALT_BY
    }],
    ..oracle::GOSSAMER_CHAINS
};
