use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

/// "This creature becomes a copy of that creature, except it has this ability" (CR 707.2, 707.9a): no choice, for good (CR 611.2a), and
/// the creature as it last was if it has left (CR 608.2h).
fn become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(entered) = item.subject else { return Ok(()) };
    copy::this_becomes_a_copy_of(g, item, entered, |copied| copied.with_ability(item.ability), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_ENTERS,
        become_a_copy,
        "Whenever another creature enters, this creature becomes a copy of that creature, except it has this ability.",
    )],
    ..oracle::UNSTABLE_SHAPESHIFTER
};
