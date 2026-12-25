use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}").and(TAP), prevention::next_damage_to_you_this_turn::<2>, "{3}, {T}: Prevent the next 2 damage that would be dealt to you this turn.")],
    granted_preventions: &[GrantedPreventionDef { hint: "prevents up to 2 damage", ..prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to you this turn.") }],
    ..oracle::CONSERVATOR
};
