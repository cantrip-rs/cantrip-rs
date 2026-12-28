use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Pay 1 life: Prevent the next 1 damage that would be dealt to this creature this turn." The life is paid as the cost; the
/// shield is on this creature, so the ability has no target (CR 615.7).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::pay_life(1),
        prevention::next_1_damage_to_this_this_turn,
        "Pay 1 life: Prevent the next 1 damage that would be dealt to this creature this turn.",
    )],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to this creature this turn.")],
    ..oracle::ETHEREAL_CHAMPION
};
