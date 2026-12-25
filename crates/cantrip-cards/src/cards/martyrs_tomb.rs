use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// Prevent the next 1 damage that would be dealt to the target creature this turn (CR 615.7), a shield on the target (CR 608.2b).
fn prevent_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 1);
    Ok(())
}

/// "Pay 2 life: Prevent the next 1 damage that would be dealt to target creature this turn." (CR 119.4): the life is paid as
/// the cost, before the shield is made.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        life(2),
        prevent_one,
        "Pay 2 life: Prevent the next 1 damage that would be dealt to target creature this turn.",
    )
    .targets(&[targets::CREATURE])],
    granted_preventions: &[prevention::ANY_DAMAGE.text(
        "Prevent the next 1 damage that would be dealt to target creature this turn.",
    )],
    ..oracle::MARTYRS_TOMB
};
