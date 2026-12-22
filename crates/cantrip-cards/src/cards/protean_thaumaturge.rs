use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may have this creature become a copy of another target creature, except it has this ability." (CR 707.2, 707.9a, 611.2a):
/// the target's copiable values as the ability resolves, with this very ability among them, so it triggers again as the copy and a
/// copy of this creature has it too. No duration is stated, so it lasts while the permanent stays on the battlefield (the ruling).
/// Nothing is asked if the target is no longer legal (CR 608.2b).
fn may_become_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    const ASK: Question = Question::new("Copy", "become a copy of the targeted creature?", "It keeps this ability", "Become a copy", "Keep current form");
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may_this_card(g, item, Purpose::Ask(&ASK))? {
        let values = g.copiable_values(creature).with_ability(item.ability);
        g.become_copy(item.object, item.object, values, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        may_become_copy,
        "Constellation — Whenever an enchantment you control enters, you may have this creature become a copy of another target creature, except it has this ability.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::PROTEAN_THAUMATURGE
};
