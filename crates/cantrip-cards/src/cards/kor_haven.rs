use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "{1}{W}, {T}: Prevent all combat damage that would be dealt by target attacking creature this turn" (CR 615.1, 602.2).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}{W}").and(TAP), prevention::all_combat_damage_dealt_by_target_this_turn,
            "{1}{W}, {T}: Prevent all combat damage that would be dealt by target attacking creature this turn.")
            .targets(&[targets::ATTACKING_CREATURE]),
    ],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_BY.text("Prevent all combat damage that would be dealt by target attacking creature this turn.")],
    ..oracle::KOR_HAVEN
};
