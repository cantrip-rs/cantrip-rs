use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "The Ever-Changing 'Dane becomes a copy of the sacrificed creature, except it has this ability" (CR 707.2, 707.9a): the copiable
/// values of the creature the sacrifice, the first part of the cost, took, as it last was on the battlefield (CR 608.2h): what it was a copy of, not
/// the card in the graveyard. The effect states no duration, so it lasts (CR 611.2a).
fn become_copy_of_sacrificed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = g.history().ability_cost_objects(item.serial, CostPart(0)).next();
    let Some(creature) = sacrificed else { return Ok(()) };
    let copied = g.copiable_values(creature);
    let values = copied.with_ability(item.ability);
    g.become_copy(item.object, item.object, copied, values, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::another_creature)),
        become_copy_of_sacrificed,
        "{1}, Sacrifice another creature: The Ever-Changing 'Dane becomes a copy of the sacrificed creature, except it has this ability.",
    )],
    ..oracle::THE_EVER_CHANGING_DANE
};
