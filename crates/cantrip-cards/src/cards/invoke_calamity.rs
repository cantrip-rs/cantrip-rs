use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "You may cast up to two instant and/or sorcery spells with total mana value 6 or less from your graveyard and/or hand without
/// paying their mana costs. If those spells would be put into your graveyard, exile them instead. Exile Invoke Calamity." (CR
/// 608.2g, 118.9, 614.1a): one is cast after the other, the second within what the first left of the six. The cards are found anew
/// for the second, so a card discarded to cast the first is in the graveyard to be cast.
fn cast_up_to_two_within_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let terms = CastTerms { instead: Some(ManaCost::ZERO), exile_instead: ExileInstead::Spell, ..CastTerms::default() };
    let mut left = 6;
    for _ in 0..2 {
        let cards: Vec<ObjectId> = g.state().zone(Zone::hand(you)).iter().copied().chain(g.state().graveyard_cards(you)).collect();
        choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &cards, 1, terms, |g, card, way| {
            let spell = g.chars_as_cast(card, way.way, you);
            (spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && u32::from(way.mana_value) <= left
        })?;
        // The spell just cast is the one of these cards now on the stack.
        let Some(spell) = cards.iter().filter_map(|&card| g.obj(card).became).find(|&now| g.obj(now).zone.is(ZoneKind::Stack)) else { break };
        left -= g.mana_value(spell);
    }
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], cast_up_to_two_within_six), ..oracle::INVOKE_CALAMITY };
