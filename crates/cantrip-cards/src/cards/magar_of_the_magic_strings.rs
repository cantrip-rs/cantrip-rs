use cantrip_api::*;
use cantrip_mechanics::{copy, replacements, targets, triggers};
use cantrip_oracle as oracle;

/// "You may create a copy of the card with the noted name. You may cast the copy without paying its mana cost" (CR 707.14, 608.2g):
/// the card noted for this creature, as it last existed in the graveyard, and where the copy is cast from. A copy of the creature has
/// none noted (the ruling).
fn may_cast_a_copy_of_the_noted_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = g.state().chosen_card(g.linked(item)) else { return Ok(()) };
    copy::may_cast_a_copy_of_the_card_noted_without_paying(g, item.controller, card)
}

/// "If this creature would leave the battlefield" (CR 614.1a, 614.6), for anywhere but exile.
fn this_would_leave_the_battlefield(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.object == asker.source && z.from.is(ZoneKind::Battlefield) && !z.to.is(ZoneKind::Exile))
}

/// What the card is while face down (CR 708.2a): a 3/3 creature with these two abilities and nothing else, no name, color, creature
/// type or mana cost (the ruling). These are its copiable values.
static FACE_DOWN_CREATURE: CardDef = CardDef {
    name: "",
    has_cost: false,
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    text: "Whenever this creature deals combat damage to a player, you may create a copy of the card with the noted name. You may cast the copy without paying its mana cost.\nIf this creature would leave the battlefield, exile it instead of putting it anywhere else.",
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        may_cast_a_copy_of_the_noted_card,
        "Whenever this creature deals combat damage to a player, you may create a copy of the card with the noted name. You may cast the copy without paying its mana cost.",
    )],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        this_would_leave_the_battlefield,
        replacements::exile_instead_apply,
        "exile it instead of putting it anywhere else",
    )],
    face_down: true,
    ..CardDef::BLANK
};
pub static EXTRA: &[&CardDef] = &[&FACE_DOWN_CREATURE];

/// "Note the name of target instant or sorcery card in your graveyard and put it onto the battlefield face down" (CR 708.2a): the note
/// is the creature's, for its own trigger alone, so each card put down this way is remembered by the creature it is.
fn note_it_and_put_it_onto_the_battlefield_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let name = g.chars(card).card;
    let values = g.card_id(&FACE_DOWN_CREATURE);
    if let Some(creature) = g.put_onto_battlefield_face_down_as(card, item.controller, values)? {
        g.remember_chosen_name(g.text_linked(creature), name);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}{R}"),
        note_it_and_put_it_onto_the_battlefield_face_down,
        "{1}{B}{R}: Note the name of target instant or sorcery card in your graveyard and put it onto the battlefield face down. It's a 3/3 creature with \"Whenever this creature deals combat damage to a player, you may create a copy of the card with the noted name. You may cast the copy without paying its mana cost\" and \"If this creature would leave the battlefield, exile it instead of putting it anywhere else.\"",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    ..oracle::MAGAR_OF_THE_MAGIC_STRINGS
};
