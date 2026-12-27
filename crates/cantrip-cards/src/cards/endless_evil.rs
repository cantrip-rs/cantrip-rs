use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of enchanted creature, except the token is 1/1" (CR 707.2, 707.9b, 608.2h): the creature the Aura is
/// attached to as this resolves, or was as the Aura left the battlefield - none if it had left before the Aura (CR 704.5m).
fn copy_enchanted_creature_as_a_1_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = g.last_attached_to(item.object) else { return Ok(()) };
    let values = g.copiable_values(creature).sized(1, 1);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// "When enchanted creature dies, if that creature was a Horror" (CR 603.4, 603.10a, 205.3m): as it last was on the battlefield, which
/// nothing changes later, the type read through this card's words.
fn enchanted_horror_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let fired = triggers::attached_creature_dies_about_it(q, source, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    q.chars(creature).has_subtype(q.words(source).subtype(Subtype::Horror)).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            copy_enchanted_creature_as_a_1_1,
            "At the beginning of your upkeep, create a token that's a copy of enchanted creature, except the token is 1/1.",
        ),
        triggered(
            when(EventMask::ZONE_CHANGE, enchanted_horror_dies),
            attach::return_this_aura_card_to_hand,
            "When enchanted creature dies, if that creature was a Horror, return this card to its owner's hand.",
        ),
    ],
    ..oracle::ENDLESS_EVIL
};
