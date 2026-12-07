use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may have it become a copy of another target Dinosaur you control, except its name is
/// Sunfrill Imitator and it has this ability." (CR 707.2, 707.9a-b, 611.2a-b): the target's copiable values (what it copies,
/// if it is a copy itself - CR 707.3) with the name and this ability as exceptions, so they are copiable values too. No
/// duration is stated, so it lasts while the permanent stays on the battlefield. A target no longer legal means the ability
/// does not resolve (CR 608.2b); the "may" is the choice not to copy it.
fn become_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    const ASK: Question = Question::new("Copy", "become a copy of the targeted Dinosaur?", "It keeps this name and ability", "Become a copy", "Keep current form");
    let Some(dinosaur) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may_this_card(g, item, Purpose::Ask(&ASK))? {
        let values = g.copiable_values(dinosaur).named("Sunfrill Imitator").with_ability(item.ability);
        g.become_copy(item.object, item.object, values, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        become_copy,
        "Whenever this creature attacks, you may have it become a copy of another target Dinosaur you control, except its name is Sunfrill Imitator and it has this ability.",
    )
    .targets(&[target(targets::another_permanent_of_subtype_you_control::<{ lands::sub(Subtype::Dinosaur) }>)])],
    ..oracle::SUNFRILL_IMITATOR
};
