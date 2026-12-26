use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy two target nonblack creatures unless either one is a color the other isn't. They can't be regenerated" (CR 701.19c,
/// 105.2): the colors are compared as the spell resolves (CR 608.2h) and must be the same ones. Two colorless creatures are
/// destroyed. If either target is no longer legal its colors can't be determined, so nothing is destroyed (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let (Some(first), Some(second)) = (targets::object(g, item, 0), targets::object(g, item, 1))
        && g.chars(first).colors == g.chars(second).colors
    {
        g.destroy_all_no_regen(&[first, second]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE.between(2, 2)], effect),
    ..oracle::DEAD_RINGERS
};
