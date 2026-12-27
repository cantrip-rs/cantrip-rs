use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Proliferate. Target creature you control fights up to one target creature you don't control." The proliferate comes
/// first (CR 608.2c) and takes no target, so it happens even if a target has become illegal; the fight then happens only
/// if both creatures are still legal (CR 701.14b), and with no second target it is simply not carried out.
fn proliferate_then_fight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::proliferate(g, item)?;
    g.end_sentence();
    fight::first_target_fights_second(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL.optional()], proliferate_then_fight),
    ..oracle::SMELL_FEAR
};
