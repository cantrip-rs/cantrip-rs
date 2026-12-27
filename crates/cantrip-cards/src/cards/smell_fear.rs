use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Proliferate. Target creature you control fights up to one target creature you don't control." The proliferate comes first
/// (CR 608.2c) and takes no target, so it happens even if one target has become illegal; the fight then happens only if both
/// were legal targets (CR 701.14b), and with no second target there is none. Whether they are is checked once, before any of it
/// is done (CR 608.2b): a leveler the proliferate gives shroud or protection still fights.
fn proliferate_then_fight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let fighters = targets::object(g, item, 0).zip(targets::object(g, item, 1));
    effects::proliferate(g, item)?;
    g.end_sentence();
    if let Some((yours, theirs)) = fighters {
        g.fight(yours, theirs);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL.optional()], proliferate_then_fight),
    ..oracle::SMELL_FEAR
};
