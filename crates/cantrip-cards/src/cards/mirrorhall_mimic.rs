use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{copy, disturb, targets, triggers};
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any creature on the battlefield, except it's a Spirit in addition to its other
/// types." (CR 707.9b, 614.12): a choice made as it enters, not a target. The creature type is a word of this card's text (CR
/// 612), and the exception is copiable, so a copy of this creature is a Spirit too.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| copy.with_subtype(q.words(entering).subtype(Subtype::Spirit)))
}

/// "Create a token that's a copy of enchanted creature, except it's a Spirit in addition to its other types." (CR 707.2, 707.9b,
/// 111.1): the creature this Aura is attached to as the ability resolves, or was as it last existed if the Aura has left - a creature
/// that left with it, or since, is copied as it last existed (CR 608.2h, 113.7a). An Aura whose creature left first is put away
/// attached to nothing (CR 704.5m), and no token is created (Mechanized Production's rulings, the same words).
fn copy_enchanted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = g.last_attached_to(item.object) else { return Ok(()) };
    copy::create_token_copy_with_subtype(g, item.object, item.controller, creature, Subtype::Spirit, false)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        copy_enchanted_creature,
        "At the beginning of your upkeep, create a token that's a copy of enchanted creature, except it's a Spirit in addition to its other types.",
    )],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::GHASTLY_MIMICRY
};

pub static CARD: CardDef = CardDef {
    enters_as_copy: Some(enter_as_copy),
    ways: &[disturb::way(cost("{3}{U}{U}"), "Disturb {3}{U}{U}")],
    back: Some(&BACK),
    ..oracle::MIRRORHALL_MIMIC
};
