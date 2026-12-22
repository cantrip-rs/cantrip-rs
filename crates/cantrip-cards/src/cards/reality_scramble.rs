use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Target permanent you own" (CR 108.3, 115.1): whoever controls it.
fn permanent_you_own(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.obj(id).owner == asker.controller)
}

/// "Put target permanent you own on the bottom of your library. Reveal cards from the top of your library until you reveal a card
/// that shares a card type with that permanent. Put that card onto the battlefield and the rest on the bottom of your library in a
/// random order." (CR 701.20, 205.2a, 401.4) The permanent's types are those it last had on the battlefield (CR 608.2h, the ruling).
/// With no such card the whole library is revealed and nothing enters (the ruling).
fn scramble(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    g.put_into_library(&[permanent], LibraryPlace::Bottom);
    g.end_sentence();
    let shares_a_type = |q: &dyn Query, card: ObjectId| select::objects_share_a_card_type(q, &[permanent, card]);
    let (found, rest) = library::reveal_until(g, you, &shares_a_type);
    if let Some(card) = found {
        g.put_onto_battlefield(card, you, false)?;
    }
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Retrace]),
    spell: spell(&[target(permanent_you_own)], scramble),
    ..oracle::REALITY_SCRAMBLE
};
