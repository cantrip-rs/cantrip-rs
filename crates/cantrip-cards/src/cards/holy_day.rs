use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[GrantedPreventionDef {
        hint: "Prevent all combat damage that would be dealt this turn.",
        damage: "damage",
        ..prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")
    }],
    ..oracle::HOLY_DAY
};
