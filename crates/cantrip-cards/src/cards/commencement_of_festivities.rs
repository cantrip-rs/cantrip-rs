use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt to players this turn" (CR 615.1, 510.2, 120.3).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[prevention::COMBAT_DAMAGE_TO_PLAYERS.text("Prevent all combat damage that would be dealt to players this turn.")],
    ..oracle::COMMENCEMENT_OF_FESTIVITIES
};
