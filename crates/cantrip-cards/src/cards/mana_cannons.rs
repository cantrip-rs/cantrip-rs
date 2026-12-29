use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a multicolored spell, this enchantment deals X damage to any target, where X is the number of colors that
/// spell is" (CR 105.2, 603.2, 608.2h): the colors of that spell as this resolves, or as they last were if it has left the stack.
fn deal_damage_equal_to_the_spells_colors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = triggers::colors_of_that_spell(g, item);
    damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::MULTICOLORED_SPELL_YOU_CAST_ABOUT_IT,
        deal_damage_equal_to_the_spells_colors,
        "Whenever you cast a multicolored spell, this enchantment deals X damage to any target, where X is the number of colors that spell is.",
    )
    .targets(&[targets::ANY])],
    ..oracle::MANA_CANNONS
};
