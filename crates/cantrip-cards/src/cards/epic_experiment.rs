use cantrip_api::*;
use cantrip_mechanics::{choose, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top X cards of your library. You may cast instant and sorcery spells with mana value X or less from among them
/// without paying their mana costs. Then put all cards exiled this way that weren't cast into your graveyard." (CR 608.2g, 118.9,
/// 601.3e): each spell is judged by the way it would be cast, and the cards are cast one at a time, so the last cast resolves
/// first. X in a cast card's cost is 0 (CR 107.3b).
fn experiment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = item.x;
    let top = top_of_library(g, you, x as usize);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    let terms = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &exiled, usize::MAX, terms, |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        way.mana_value <= x && (spell.is(CardType::Instant) || spell.is(CardType::Sorcery))
    })?;
    g.end_sentence();
    let rest: Vec<ObjectId> = exiled.into_iter().filter(|&card| g.obj(card).became.is_none()).collect();
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], experiment), ..oracle::EPIC_EXPERIMENT };
