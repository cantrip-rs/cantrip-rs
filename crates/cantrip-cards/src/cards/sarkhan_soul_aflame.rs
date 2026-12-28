use cantrip_api::*;
use cantrip_mechanics::triggers::DRAGON_YOU_CONTROL_ENTERS;
use cantrip_mechanics::{cost_reduction, effects, lands};
use cantrip_oracle as oracle;

const BECOME_COPY: Question = Question::new(
    "BecomeCopy",
    "have Sarkhan become a copy of the creature that entered until end of turn?",
    "Its name stays Sarkhan, Soul Aflame and it's legendary",
    "Become a copy",
    "Don't",
);

/// "You may have Sarkhan become a copy of it until end of turn, except its name is Sarkhan, Soul Aflame and it's legendary in
/// addition to its other types." (CR 707.2, 707.9b, 611.2a): the copiable values of the Dragon that entered - what it is copying
/// if it is a copy by now, a token's as the effect that made it stated them (CR 707.2, the rulings) - read as the ability
/// resolves, as it last existed if it has left the battlefield (CR 608.2h), with the two exceptions part of the copiable values.
/// Not its counters, status or other effects. Sarkhan stays the same object (CR 707.4), with its own counters and damage. The
/// question is asked only while Sarkhan is still the permanent whose ability this is (CR 400.7).
fn may_become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(dragon) = item.subject else { return Ok(()) };
    if effects::ask_may_this_card(g, item, Purpose::Ask(&BECOME_COPY))? {
        let copied = g.copiable_values(dragon);
        let values = copied.named("Sarkhan, Soul Aflame").legendary();
        g.become_copy(item.object, item.object, copied, values, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Dragon) }>],
    abilities: &[triggered(
        DRAGON_YOU_CONTROL_ENTERS,
        may_become_a_copy,
        "Whenever a Dragon you control enters, you may have Sarkhan become a copy of it until end of turn, except its name is Sarkhan, Soul Aflame and it's legendary in addition to its other types.",
    )],
    ..oracle::SARKHAN_SOUL_AFLAME
};
