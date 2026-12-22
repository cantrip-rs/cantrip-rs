//! Polluted Cistern // Dim Oubliette, a Room (CR 709.5): each door is only what its text does; the Room has the abilities of its
//! unlocked doors (`layers::doors`). Polluted Cistern's ability is always on while its door is unlocked; Dim Oubliette's is
//! the "when you unlock this door" trigger of the right door.

use cantrip_api::*;
use cantrip_mechanics::{card_types_among, effects, library, select, triggers};
use cantrip_oracle as oracle;

/// "Each opponent loses 1 life for each card type among those cards" (CR 205.2a): the batch the trigger named, read from
/// `Game::event_objects`, each card type counted once however many cards have it (`card_types_among`).
fn each_opponent_loses_life_for_each_card_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.event_objects(item).to_vec();
    let types = card_types_among(g, &cards);
    g.each_opponent_loses_life(item.controller, types as i32);
    Ok(())
}

/// "Mill three cards, then return a creature card from your graveyard to the battlefield" (CR 701.17a, 608.2c, 608.2d): the
/// mill is complete first, so a creature it put into your graveyard can be the one returned; the creature is chosen as the
/// ability resolves, not targeted, and it enters untapped under your control.
fn mill_three_then_return_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::you_mill::<3>(g, item)?;
    library::return_a_card_from_your_graveyard_to_the_battlefield(g, item, select::creature_cards(select::as_many_as_can(1)))
}

pub static POLLUTED_CISTERN: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::cards_put_into_your_graveyard_from_your_library),
        each_opponent_loses_life_for_each_card_type,
        "Whenever one or more cards are put into your graveyard from your library, each opponent loses 1 life for each card type among those cards.",
    )
    .once_per_batch()],
    ..oracle::POLLUTED_CISTERN
};

pub static DIM_OUBLIETTE: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_UNLOCK_THIS_RIGHT_DOOR,
        mill_three_then_return_a_creature,
        "When you unlock this door, mill three cards, then return a creature card from your graveyard to the battlefield.",
    )],
    ..oracle::DIM_OUBLIETTE
};

pub static CARD: CardDef = CardDef { split: Some((&POLLUTED_CISTERN, &DIM_OUBLIETTE)), ..oracle::POLLUTED_CISTERN_DIM_OUBLIETTE };

pub static EXTRA: &[&CardDef] = &[&POLLUTED_CISTERN, &DIM_OUBLIETTE];
