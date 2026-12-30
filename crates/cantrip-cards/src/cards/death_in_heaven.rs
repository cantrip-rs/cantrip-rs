use cantrip_api::*;
use cantrip_mechanics::{face_down, targets};
use cantrip_oracle as oracle;

/// "Target player mills two cards, then exiles their graveyard." (CR 701.17a, 406.2): every card there once the two are milled, exiled
/// with this enchantment (CR 607.2a).
fn mill_two_then_exile_the_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.mill(player, 2);
    g.end_sentence();
    let graveyard = g.state().zone(Zone::graveyard(player)).to_vec();
    g.exile_with(&graveyard, g.linked(item), false);
    Ok(())
}

/// "Put all creature cards exiled with this enchantment onto the battlefield face down under your control. They're 2/2 Cyberman
/// artifact creatures." (CR 708.2a, 110.2a): both chapters' cards, all entering together, whoever owns them.
fn put_them_onto_the_battlefield_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    let cards: Vec<(ObjectId, PlayerId)> = exiled.into_iter().filter(|&card| g.chars(card).is(CardType::Creature)).map(|card| (card, item.controller)).collect();
    let cyberman = g.card_id(&face_down::CYBERMAN);
    g.put_all_onto_battlefield_face_down_as(&cards, cyberman)?;
    Ok(())
}

const MILL_THEN_EXILE: &str = "I, II \u{2014} Target player mills two cards, then exiles their graveyard.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, mill_two_then_exile_the_graveyard, MILL_THEN_EXILE).targets(&[targets::PLAYER]),
        chapter(2, mill_two_then_exile_the_graveyard, MILL_THEN_EXILE).targets(&[targets::PLAYER]),
        chapter(
            3,
            put_them_onto_the_battlefield_face_down,
            "III \u{2014} Put all creature cards exiled with this enchantment onto the battlefield face down under your control. They're 2/2 Cyberman artifact creatures.",
        ),
    ],
    ..oracle::DEATH_IN_HEAVEN
};

pub static EXTRA: &[&CardDef] = &[&face_down::CYBERMAN];
