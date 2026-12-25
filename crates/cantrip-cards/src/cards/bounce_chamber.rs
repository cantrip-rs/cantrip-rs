use cantrip_api::*;
use cantrip_mechanics::{attractions, choose, effects, select};
use cantrip_oracle as oracle;

/// "Visit — Return a creature you don't control with the lowest toughness among creatures you don't control to its owner's
/// hand. (If multiple creatures are tied, choose any one of them.)" Nothing is targeted. The candidates are the creatures
/// the visitor's opponents control as the ability resolves, the ones with the least toughness among them (CR 208.1). When
/// several are tied, the visitor chooses one of the tied creatures; the creatures the visitor controls never count.
fn return_a_lowest_toughness_creature_you_dont_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(&*g).into_iter().filter(|&id| g.controller(id) != you).collect();
    let Some(lowest) = creatures.iter().filter_map(|&id| g.chars(id).toughness).min() else { return Ok(()) };
    let tied: Vec<ObjectId> = creatures.into_iter().filter(|&id| g.chars(id).toughness == Some(lowest)).collect();
    let chosen = choose::select(g, you, item.object, Purpose::ReturnToHand, tied, select::Selection::of(select::exactly(1), &[select::CREATURE]))?;
    if let Some(&creature) = chosen.first() {
        g.return_to_hand(&[creature]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        return_a_lowest_toughness_creature_you_dont_control,
        "Visit — Return a creature you don't control with the lowest toughness among creatures you don't control to its owner's hand. (If multiple creatures are tied, choose any one of them.)",
    )],
    ..oracle::BOUNCE_CHAMBER
};
