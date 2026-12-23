use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, statics, your_upkeep};
use cantrip_oracle as oracle;

/// "Return this card from your graveyard to the battlefield, then sacrifice a creature" (CR 400.7, 701.21a): the card returns as a
/// new object, and its controller then sacrifices a creature of their choice, which may be this card.
fn return_then_sacrifice_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let returned = g.put_onto_battlefield(item.object, item.controller, false)?;
    sacrifice_chosen(g, item.controller, returned, 1, |c| c.is(CardType::Creature))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_per_artifact_you_control::<1, 0>,
        "This creature gets +1/+0 for each artifact you control.",
    )],
    abilities: &[ability(
        cost("{B}{B}"),
        return_then_sacrifice_a_creature,
        "{B}{B}: Return this card from your graveyard to the battlefield, then sacrifice a creature. Activate only during your upkeep.",
    )
    .condition(your_upkeep)
    .from(ZoneKind::Graveyard)],
    ..oracle::NIM_DEVOURER
};
