use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets};
use cantrip_oracle as oracle;

/// "You may sacrifice a Food. If you do, target creature gets +4/+4 until end of turn. Otherwise, that creature gets +2/+2
/// until end of turn." (CR 608.2c-d, 701.21a, 118.12): the Food is chosen and sacrificed as the spell resolves, not as a
/// cost; +4/+4 only if one really was.
fn bravery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = !effects::may_sacrifice(g, item.controller, item.object, select::FOOD_CARD)?.is_empty();
    g.end_sentence();
    if sacrificed {
        effects::target_creature_gets::<4, 4>(g, item)
    } else {
        effects::target_creature_gets::<2, 2>(g, item)
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], bravery), ..oracle::PIPPINS_BRAVERY };
