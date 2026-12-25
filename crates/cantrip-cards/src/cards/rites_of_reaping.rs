use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 until end of turn. Another target creature gets -3/-3 until end of turn." (CR 611.2a, 115.3): the second
/// target is another creature than the first.
fn grow_one_and_shrink_another(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_target_creature_gets(g, item, &[(3, 3), (-3, -3)])
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN], grow_one_and_shrink_another),
    ..oracle::RITES_OF_REAPING
};
