use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Return target nonland permanent to its owner's hand." then "Amass Zombies 1." (CR 701.47a): a single-target spell whose target
/// has become illegal doesn't resolve, so nothing is amassed (CR 608.2b).
fn bounce_then_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    amass_zombies::<1>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], bounce_then_amass),
    ..oracle::CALLOUS_DISMISSAL
};
