use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, effects, targets};
use cantrip_oracle as oracle;

/// "Cast into the Fire deals 1 damage to each of up to two target creatures." (CR 115.1a, 608.2b): one slot of up to two; each
/// still legal is dealt 1.
fn one_to_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 1);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(one_to_each, "Cast into the Fire deals 1 damage to each of up to two target creatures.")
        .targets(&[up_to(2, targets::CREATURE.filter)]),
    mode(effects::exile_first_target, "Exile target artifact.").targets(&[targets::ARTIFACT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CAST_INTO_THE_FIRE };
