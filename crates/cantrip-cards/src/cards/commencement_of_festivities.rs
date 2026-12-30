use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

fn combat_damage_to_a_player(_: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && matches!(d.target, Target::Player(_))
}

/// "Prevent all combat damage that would be dealt to players this turn" (CR 615.1, 510.2, 120.3): to any player.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all combat damage dealt to players",
        applies: combat_damage_to_a_player,
        ..prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt to players this turn.")
    }],
    ..oracle::COMMENCEMENT_OF_FESTIVITIES
};
