use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// Prevent the next 1 damage that would be dealt to the target creature this turn (CR 615.7), a shield on the target (CR 608.2b).
fn prevent_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 1);
    Ok(())
}

/// "{2}: Prevent the next 1 damage that would be dealt to target creature this turn. Any player may activate this ability." (CR 602.2):
/// any player may activate it, so the cost is paid and the shield made by whoever activates it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        prevent_one,
        "{2}: Prevent the next 1 damage that would be dealt to target creature this turn. Any player may activate this ability.",
    )
    .targets(&[targets::CREATURE])
    .any_player_may_activate()],
    granted_preventions: &[prevention::ANY_DAMAGE.text(
        "Prevent the next 1 damage that would be dealt to target creature this turn.",
    )],
    ..oracle::SAMITE_SANCTUARY
};
