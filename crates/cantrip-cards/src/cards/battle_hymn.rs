use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Add {R} for each creature you control." (CR 106.4, 608.2h): one red mana for each creature its controller controls as the
/// spell resolves, possibly none, all of it added at once. Circle of Dreams Druid and Gaea's Cradle count the same
/// creatures for a mana ability.
fn add_red_for_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count();
    g.add_mana(item.controller, Mana::R, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], add_red_for_each_creature_you_control), ..oracle::BATTLE_HYMN };
