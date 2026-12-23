use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, targets};
use cantrip_oracle as oracle;

/// "Counter target activated ability from an artifact source and destroy that artifact if it's on the battlefield." (CR 701.6a,
/// 701.8a, 113.7a): the artifact is the source of the ability as it was on the stack. It is destroyed only if it is still on the
/// battlefield as this resolves, and the ability is countered even if its source has left (CR 113.7a).
fn counter_and_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(countered) = counter_target_ability(g, item, 0) else { return Ok(()) };
    if g.is_on_battlefield(countered.object) {
        g.destroy(countered.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(SACRIFICE_THIS),
        counter_and_destroy,
        "{G}, Sacrifice this creature: Counter target activated ability from an artifact source and destroy that artifact if it's on the battlefield. (Mana abilities can't be targeted.)",
    )
    .targets(&[target(targets::activated_ability_from_an_artifact_source)])],
    ..oracle::OUPHE_VANDALS
};
