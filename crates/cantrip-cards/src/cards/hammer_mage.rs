use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all artifacts with mana value X or less." Every such artifact goes at once, whoever controls it.
fn destroy_artifacts_up_to_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_artifacts_with_mana_value_at_most(g, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{R}").and(TAP).and(discard_cards(1)),
        destroy_artifacts_up_to_x,
        "{X}{R}, {T}, Discard a card: Destroy all artifacts with mana value X or less.",
    )],
    ..oracle::HAMMER_MAGE
};
