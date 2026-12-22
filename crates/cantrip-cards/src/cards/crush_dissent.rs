use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {2}." then "Amass Zombies 2." (CR 118.12, 701.47a): the amass happens even when
/// the spell cannot be countered or its controller pays, because this spell still resolves with its one target legal.
fn counter_unless_pays_then_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target_unless_pays::<2>(g, item)?;
    amass_zombies::<2>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_unless_pays_then_amass),
    ..oracle::CRUSH_DISSENT
};
