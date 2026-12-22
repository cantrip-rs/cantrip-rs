use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Refuse deals damage to target spell's controller equal to that spell's mana value." (CR 120.3, 202.3): the mana value is
/// read as it resolves, from the spell that is the target (nothing if that spell is no longer a legal target, CR 608.2b).
fn refuse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let amount = g.mana_value(spell);
    let controller = g.controller(spell);
    g.damage(item.object, Target::Player(controller), amount);
    Ok(())
}

pub static REFUSE: CardDef = CardDef { spell: spell(&[targets::SPELL], refuse), ..oracle::REFUSE };

/// "Copy target instant or sorcery spell. You may choose new targets for the copy." (CR 707.10)
pub static COOPERATE: CardDef = CardDef { spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], copy::copy_target_spell), ..oracle::COOPERATE };

pub static CARD: CardDef = CardDef { split: Some((&REFUSE, &COOPERATE)), ..oracle::REFUSE_COOPERATE };
pub static EXTRA: &[&CardDef] = &[&REFUSE, &COOPERATE];
