use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Sacrifice it unless you return an enchantment to its owner's hand" (CR 608.2d, 701.21a): any enchantment on the battlefield, an
/// opponent's too, chosen as the ability resolves without being targeted (Drake Familiar's ruling, 2005-10-01). With none chosen, or
/// none there, the Familiar is sacrificed.
fn sacrifice_this_unless_you_return_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let enchantments: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Enchantment)).collect();
    let returned = choose::select(g, item.controller, item.object, Purpose::ReturnToHand, enchantments, select::ENCHANTMENT_CARD)?;
    if returned.is_empty() {
        g.sacrifice(item.controller, &[item.object]);
    } else {
        g.return_to_hand(&returned);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        sacrifice_this_unless_you_return_an_enchantment,
        "When this creature enters, sacrifice it unless you return an enchantment to its owner's hand.",
    )],
    ..oracle::DRAKE_FAMILIAR
};
