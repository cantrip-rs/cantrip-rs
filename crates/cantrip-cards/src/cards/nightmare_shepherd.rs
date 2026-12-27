use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

fn may_exile_for_a_nightmare(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if effects::may_exile_that_creature(g, item)?.is_empty() {
        return Ok(());
    }
    let nightmare = g.words(item.object).subtype(Subtype::Nightmare);
    let values = g.copiable_values(creature).sized(1, 1).with_subtype(nightmare);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// The token copies the creature as it last was on the battlefield (CR 707.2, 608.2h), except that it is 1/1, which leaves behind an
/// ability that would define its power and toughness (CR 707.9d), and a Nightmare besides its other types. Nothing is made unless the
/// creature's card was exiled (CR 118.12).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES_ABOUT_IT,
        may_exile_for_a_nightmare,
        "Whenever another nontoken creature you control dies, you may exile it. If you do, create a token that's a copy of that creature, except it's 1/1 and it's a Nightmare in addition to its other types.",
    )],
    ..oracle::NIGHTMARE_SHEPHERD
};
