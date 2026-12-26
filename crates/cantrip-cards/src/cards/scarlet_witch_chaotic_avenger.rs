use cantrip_api::*;
use cantrip_mechanics::{choose, library, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Look at the top two cards of your library, then exile them face down. Then you may cast a Hero or noncreature spell from among cards
/// exiled with Scarlet Witch without paying its mana cost" (CR 406.3, 607.2a, 608.2g, 118.9): every card her ability exiled, this time
/// or before, that this player may look at (CR 406.3b). What is asked is the spell it would be (CR 601.3e), a land being none.
fn exile_two_then_may_cast_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 2);
    let exiled = g.exile_face_down(&top, Some(g.linked(item)));
    g.look_at(you, &exiled);
    g.end_sentence();
    let cards: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter(|&card| library::may_look_at_exiled(g, you, card)).collect();
    let hero = g.words(item.object).subtype(Subtype::Hero);
    let free = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &cards, 1, free, |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        !spell.is(CardType::Creature) || spell.has_subtype(hero)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        exile_two_then_may_cast_one,
        "Whenever Scarlet Witch deals combat damage to a player, look at the top two cards of your library, then exile them face down. Then you may cast a Hero or noncreature spell from among cards exiled with Scarlet Witch without paying its mana cost.",
    )],
    ..oracle::SCARLET_WITCH_CHAOTIC_AVENGER
};
