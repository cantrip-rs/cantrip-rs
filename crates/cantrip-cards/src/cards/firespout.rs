use cantrip_api::*;
use cantrip_mechanics::{effects, spent};
use cantrip_oracle as oracle;

/// "Firespout deals 3 damage to each creature without flying if {R} was spent to cast this spell and 3 damage to each creature with
/// flying if {G} was spent to cast this spell. (Do both if {R}{G} was spent.)" (CR 601.2h, 120.3): what was spent on the whole cost
/// is asked as it resolves (a copy had nothing spent), and all the damage is dealt together.
fn firespout(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = Asker::spell(item.object, item.controller);
    let red = spent::one::<{ Mana::R as u8 }>(g, &asker);
    let green = spent::one::<{ Mana::G as u8 }>(g, &asker);
    effects::damage_each_creature_where(g, item, 3, |g, id| if g.chars(id).keywords.has(Keyword::Flying) { green } else { red });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], firespout), ..oracle::FIRESPOUT };
