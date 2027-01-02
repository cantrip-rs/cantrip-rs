use cantrip_api::*;
use cantrip_mechanics::{effects, library, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "You may look at the top five cards of your library. If you do, you may put a creature card that shares a creature type with
/// enchanted creature from among them onto the battlefield, then you put the rest of those cards on the bottom of your library
/// in any order." (CR 608.2c, 401.4, 205.3m): the creature types are those of the creature as the ability resolves, or as it or
/// the Aura last was (CR 608.2h).
fn call(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !effects::ask_may(g, you, item.object, Purpose::Optional)? {
        return Ok(());
    }
    let types = g.last_attached_to(item.object).map(|creature| g.chars(creature).subtypes);
    let shares = |q: &dyn Query, card: ObjectId| {
        let chars = q.chars(card);
        chars.is(CardType::Creature) && types.is_some_and(|mine| statics::shares_creature_type(mine, chars.subtypes))
    };
    library::look_at_top_onto_battlefield(g, you, item.object, 5, 1, "creature", shares, None, false, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        call,
        "At the beginning of your upkeep, you may look at the top five cards of your library. If you do, you may put a creature card that shares a creature type with enchanted creature from among them onto the battlefield, then you put the rest of those cards on the bottom of your library in any order.",
    )],
    ..oracle::CALL_TO_THE_KINDRED
};
