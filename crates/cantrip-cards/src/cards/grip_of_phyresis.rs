use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Gain control of target Equipment, then create a 0/0 black Phyrexian Germ creature token and attach that Equipment to it" (CR 701.3a,
/// 613.1b). Control has no duration (CR 611.2a), so it outlasts the spell. The Germ is made under the caster's control, and the
/// Equipment, still the same object, is attached to it (CR 301.5c), or to the one of several the caster chooses when a replacement effect
/// makes more (`attach::the_token_to_equip`). Nothing happens when the target is illegal by now (CR 608.2b).
fn grip_of_phyresis(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(equipment) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_control_of_target(g, item)?;
    g.end_sentence();
    let made = tokens::create(g, item.controller, &tokens::GERM, 1)?;
    if let Some(germ) = attach::the_token_to_equip(g, item, equipment, &made)? {
        g.attach(equipment, germ);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::EQUIPMENT], grip_of_phyresis),
    ..oracle::GRIP_OF_PHYRESIS
};

pub static EXTRA: &[&CardDef] = &[&tokens::GERM];
