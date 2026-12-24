use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), prevention::next_damage_to_you_this_turn::<1>, "{2}: Prevent the next 1 damage that would be dealt to you this turn.")],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents up to 1 damage",
        ..prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to you this turn.")
    }],
    ..oracle::SHIELD_OF_THE_AGES
};
