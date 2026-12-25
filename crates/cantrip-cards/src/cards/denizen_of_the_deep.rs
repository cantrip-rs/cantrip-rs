use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Return each other creature you control to its owner's hand" (CR 608.2d): every creature the controller controls as the ability
/// resolves, except the ability's own source; nothing is chosen.
fn return_each_other_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
    g.return_to_hand(&others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_each_other_creature_you_control,
        "When this creature enters, return each other creature you control to its owner's hand.",
    )],
    ..oracle::DENIZEN_OF_THE_DEEP
};
