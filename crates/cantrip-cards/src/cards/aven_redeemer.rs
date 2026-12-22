use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// Prevent the next 2 damage to the target this turn (CR 615.7).
fn shield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(
        TAP,
        shield,
        "{T}: Prevent the next 2 damage that would be dealt to any target this turn.",
    )
    .targets(&[targets::ANY]),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to any target this turn.")],
    ..oracle::AVEN_REDEEMER
};
