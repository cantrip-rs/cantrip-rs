use cantrip_api::*;
use cantrip_mechanics::{effects, select, tokens};
use cantrip_oracle as oracle;

/// "You may sacrifice a creature. If you do, add {B}{B}{B}." (CR 608.2c, 701.21a, 106.4.) A loyalty ability is no mana ability (CR
/// 605.1a), so this uses the stack.
fn may_sacrifice_a_creature_for_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if effects::may_sacrifice(g, you, item.object, select::creature_permanents(select::up_to(1)))?.is_empty() {
        return Ok(());
    }
    g.add_mana(you, Mana::B, 3);
    Ok(())
}

/// "Create a Lord of the Pit token." A token created by name has the characteristics of the Oracle card of that name (CR 111.11):
/// Lord of the Pit's own definition with its upkeep ability.
fn create_a_lord_of_the_pit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &super::lord_of_the_pit::CARD, 1, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), tokens::create_zombies::<1>, "+2: Create a 2/2 black Zombie creature token."),
        ability(loyalty(0), may_sacrifice_a_creature_for_mana, "0: You may sacrifice a creature. If you do, add {B}{B}{B}.").produces_mana(),
        ability(
            loyalty(-5),
            create_a_lord_of_the_pit,
            "\u{2212}5: Create a Lord of the Pit token. (It's a {4}{B}{B}{B} 7/7 Demon creature with flying, trample, and \"At the beginning of your upkeep, sacrifice another creature. If you can't, this token deals 7 damage to you.\")",
        ),
    ],
    ..oracle::THOMIL_THE_DESTROYER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
