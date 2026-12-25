use cantrip_api::*;
use cantrip_mechanics::{each_player_keeps, one_of_each_type};
use cantrip_oracle as oracle;

/// "An artifact, a creature, an enchantment, and a planeswalker", the types in the order they are printed.
const KINDS: &[CardType] = &[CardType::Artifact, CardType::Creature, CardType::Enchantment, CardType::Planeswalker];

/// "If {B}{R} was spent to cast this spell, you choose the permanents for each player instead" (CR 601.2h): with both spent, the
/// questions about every player's permanents go to the spell's controller.
fn each_player_keeps_one_of_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spent = g.obj(item.object).spent;
    let you_choose = spent.get(Mana::B) > 0 && spent.get(Mana::R) > 0;
    each_player_keeps(g, |c| !c.is(CardType::Land), |g, who, theirs| {
        let chooser = if you_choose { item.controller } else { who };
        one_of_each_type(g, chooser, item.object, KINDS, theirs)
    })
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_player_keeps_one_of_each), ..oracle::MYTHOS_OF_SNAPDAX };
