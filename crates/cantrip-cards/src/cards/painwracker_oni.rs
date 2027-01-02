use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice a creature if you don't control an Ogre" (CR 608.2c, 701.21a): the "if" ends the sentence, so it is no
/// intervening "if" (CR 603.4): the ability triggers every upkeep and looks for an Ogre only as it resolves. Any permanent with
/// the type counts, and the controller chooses which creature, Painwracker Oni among them.
fn sacrifice_without_an_ogre(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ogre = g.words(item.object).subtype(Subtype::Ogre);
    if permanents_with_subtype_you_control(g, item.controller, ogre) == 0 {
        sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Creature))?;
    }
    Ok(())
}

/// Fear is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_without_an_ogre,
        "At the beginning of your upkeep, sacrifice a creature if you don't control an Ogre.",
    )],
    ..oracle::PAINWRACKER_ONI
};
