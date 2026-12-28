use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

static ADD: Question = Question::new("Mana", "add {C} for each creature you control that shares a creature type with it?", "", "Add", "Don't add");

/// "You may add an amount of {C} equal to the number of creatures you control that share a creature type with it." (CR
/// 608.2h, 205.3m): counted as the ability resolves, the entering creature among them while it is one of yours; if it has
/// left the battlefield, it is judged as it last existed there. A creature is counted once however many types it shares, and
/// one with no creature type shares none. Nothing is asked when there is no mana to add. The ability triggers on a creature
/// entering, not on mana, so it uses the stack (CR 605.1b).
fn add_colorless_for_the_sharing_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(entering) = item.subject else { return Ok(()) };
    let types = g.chars(entering).subtypes;
    let count = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && statics::shares_creature_type(g.chars(id).subtypes, types))
        .count() as u32;
    if count > 0 && g.ask(item.controller, RequestKind::May { source: item.object, purpose: Purpose::Ask(&ADD) })? == Answer::Yes {
        g.add_mana(item.controller, Mana::C, count);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_ENTERS_ABOUT_IT,
        add_colorless_for_the_sharing_creatures,
        "Whenever a creature enters, you may add an amount of {C} equal to the number of creatures you control that share a creature type with it.",
    )
    .produces_mana()],
    ..oracle::MANA_ECHOES
};
