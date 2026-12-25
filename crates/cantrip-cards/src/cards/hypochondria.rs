use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// Prevent the next 3 damage that would be dealt to the target this turn (CR 615.7), a shield on the target (CR 608.2b).
fn prevent_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{W}").and(discard_cards(1)),
            prevent_three,
            "{W}, Discard a card: Prevent the next 3 damage that would be dealt to any target this turn.",
        )
        .targets(&[targets::ANY]),
        ability(
            cost("{W}").and(SACRIFICE_THIS),
            prevent_three,
            "{W}, Sacrifice this enchantment: Prevent the next 3 damage that would be dealt to any target this turn.",
        )
        .targets(&[targets::ANY]),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text(
        "Prevent the next 3 damage that would be dealt to any target this turn.",
    )],
    ..oracle::HYPOCHONDRIA
};
