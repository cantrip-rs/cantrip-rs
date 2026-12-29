use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Exile target instant or sorcery card from your graveyard and target instant or sorcery card from an opponent's graveyard. Copy those
/// cards. Cast the copies if able without paying their mana costs. Exile Spelltwine." The targets still legal are exiled together (new
/// objects, CR 400.7) and copied in exile (CR 707.12).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let exiled = g.exile_all(&targets::legal_objects(g, item));
    g.end_sentence();
    let in_exile: Vec<ObjectId> = exiled.into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    let copies: Vec<ObjectId> = in_exile.into_iter().filter_map(|card| g.create_copy_in_exile(card, you)).collect();
    g.end_sentence();
    cast_if_able(g, you, item.object, copies)?;
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

/// "Cast the copies if able without paying their mana costs" (CR 608.2g, 118.9): in the order `player` likes, each cast required and so not
/// theirs to give up (`CastTerms::if_able`), and the second able to target the first. One that can't be cast, for want of a legal target or
/// of what an additional cost asks, is looked at again once the other is a spell on the stack; one never cast ceases to exist (CR 707.10a,
/// 704.5e).
fn cast_if_able(g: &mut dyn Game, player: PlayerId, source: ObjectId, mut copies: Vec<ObjectId>) -> Result<(), Suspend> {
    let mut failed: Vec<ObjectId> = Vec::new();
    loop {
        let able: Vec<ObjectId> = copies.iter().copied().filter(|&c| !failed.contains(&c) && g.could_cast_during_resolution_by(c, player)).collect();
        let next = match able[..] {
            [] => return Ok(()),
            [only] => only,
            _ => choose::select(g, player, source, Purpose::CastFree, able.clone(), select::cards(select::exactly(1)))?[0],
        };
        if g.cast_during_resolution_as(next, CastTerms { instead: Some(ManaCost::ZERO), caster: Some(player), if_able: true, ..CastTerms::default() })? {
            copies.retain(|&c| c != next);
            failed.clear();
        } else {
            failed.push(next);
        }
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD, targets::INSTANT_OR_SORCERY_CARD_IN_AN_OPPONENTS_GRAVEYARD], effect),
    ..oracle::SPELLTWINE
};
