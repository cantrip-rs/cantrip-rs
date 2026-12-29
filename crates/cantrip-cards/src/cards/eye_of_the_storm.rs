use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts an instant or sorcery card" (CR 601.2i, 603.2): any player's spell that is a card, so not a copy that was
/// cast (CR 707.12), this enchantment's own among them. About the spell, with who cast it.
fn a_player_casts_an_instant_or_sorcery_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = *event else { return None };
    triggers::player_casts_an_instant_or_sorcery_spell(q, me.source, event)?;
    q.obj(spell).is_card().then_some(Fired { subject: Target::Object(spell), data: [u32::from(player.0), 0] })
}

/// "Exile it. Then that player copies each instant or sorcery card exiled with this enchantment. For each copy, the player may cast the
/// copy without paying its mana cost." (CR 607.2a, 707.12, 608.2g): a spell no longer on the stack is not exiled, and the cards exiled
/// before are copied all the same (the ruling). The copies are the caster's, cast in the order they like as this resolves; one not cast
/// ceases to exist (CR 707.10a). The cards stay in exile.
fn exile_it_and_copy_the_storm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let caster = PlayerId(item.data[0] as u8);
    let storm = g.linked(item);
    if let Some(spell) = item.subject.object().filter(|&spell| g.obj(spell).zone.is(ZoneKind::Stack)) {
        g.exile_with(&[spell], storm, false);
    }
    g.end_sentence();
    let cards: Vec<ObjectId> = g
        .exiled_with(storm)
        .into_iter()
        .filter(|&card| g.chars(card).is(CardType::Instant) || g.chars(card).is(CardType::Sorcery))
        .collect();
    let copies: Vec<ObjectId> = cards.into_iter().filter_map(|card| g.create_copy_in_exile(card, caster)).collect();
    g.end_sentence();
    choose::cast_any_number_free(g, caster, item.object, &copies)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_an_instant_or_sorcery_card),
        exile_it_and_copy_the_storm,
        "Whenever a player casts an instant or sorcery card, exile it. Then that player copies each instant or sorcery card exiled with this enchantment. For each copy, the player may cast the copy without paying its mana cost.",
    )],
    ..oracle::EYE_OF_THE_STORM
};
