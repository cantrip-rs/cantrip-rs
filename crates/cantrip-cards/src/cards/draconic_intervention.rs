use cantrip_api::*;
use cantrip_mechanics::{effects, history, replacements};
use cantrip_oracle as oracle;

/// "An instant or sorcery card" in your graveyard: the card the additional cost exiles (CR 118.8).
fn instant_or_sorcery(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Instant) || chars.is(CardType::Sorcery)
}

/// "X is the exiled card's mana value": the card exiled for the additional cost, as it last was (CR 608.2h).
fn exiled_card_mana_value(q: &dyn Query, item: &StackItem) -> u32 {
    q.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).next().map_or(0, |card| q.mana_value(card))
}

/// "Draconic Intervention deals X damage to each non-Dragon creature, where X is the exiled card's mana value. If a creature dealt
/// damage this way would die this turn, exile it instead. Exile Draconic Intervention." The damage is dealt to every such creature
/// together; the creatures dealt damage are read from the damage events (CR 120.3, 700.4), and each is exiled instead of
/// dying this turn (CR 614.1a). The spell is exiled as its last instruction.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = exiled_card_mana_value(g, item);
    let before = g.history().head() as usize;
    let hits: Vec<(ObjectId, Target, u32)> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&creature| !g.chars(creature).has_subtype(g.words(item.object).subtype(Subtype::Dragon)))
        .map(|creature| (item.object, Target::Object(creature), x))
        .collect();
    g.damage_together(&hits);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    instruction(g, |g| {
        for creature in dealt {
            replacements::exile_if_it_would_die(g, item, 0, creature);
        }
    });
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, exile an instant or sorcery card from your graveyard" (CR 118.8).
    additional_cost: Some(exile_from_graveyard_of(1, instant_or_sorcery)),
    spell: spell(&[], effect),
    granted_replacements: &[replacements::CREATURE_EXILED_INSTEAD_OF_DYING
        .text("If a creature dealt damage this way would die this turn, exile it instead.")],
    ..oracle::DRACONIC_INTERVENTION
};
