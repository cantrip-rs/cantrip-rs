use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}"), prevention::next_damage_to_you_this_turn::<1>, "{1}{W}: Prevent the next 1 combat damage that would be dealt to you this turn.")],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents up to 1 combat damage",
        ..prevention::COMBAT_DAMAGE.text("Prevent the next 1 combat damage that would be dealt to you this turn.")
    }],
    ..oracle::DECORATED_GRIFFIN
};
