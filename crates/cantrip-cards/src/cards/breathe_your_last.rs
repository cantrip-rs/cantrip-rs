use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy target creature or planeswalker. You gain 1 life for each of its colors." (CR 701.8a, 105.2, 119.3, 608.2b): the colors
/// are those it had as the spell resolved, read before it is destroyed.
fn destroy_target_and_gain_one_life_for_each_of_its_colors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let colors = g.chars(permanent).colors.iter().count() as i32;
    g.destroy(permanent);
    g.gain_life(item.controller, colors);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], destroy_target_and_gain_one_life_for_each_of_its_colors),
    ..oracle::BREATHE_YOUR_LAST
};
