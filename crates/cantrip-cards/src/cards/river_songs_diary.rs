use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, effects, replacements, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts an instant or sorcery spell from their hand" (CR 603.2): about the spell.
fn an_instant_or_sorcery_is_cast_from_hand(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if cast_from_your_hand(q, *spell, *player) => triggers::player_casts_an_instant_or_sorcery_spell(q, source, event),
        _ => None,
    }
}

/// "If there are four or more cards exiled with this artifact" (CR 603.4, 607.2b).
fn four_or_more_exiled(q: &dyn Query, asker: &Asker) -> bool {
    q.exiled_with(q.linked_to(asker)).len() >= 4
}

/// "Choose one of them at random. You may cast it without paying its mana cost" (CR 608.2g, 118.9).
fn cast_one_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    let picked = g.choose_at_random(cards.len());
    if let Some(&card) = cards.get(picked) {
        effects::may_cast_without_paying(g, item.controller, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::SPELL_CAST, an_instant_or_sorcery_is_cast_from_hand),
            replacements::exile_it_with_this_as_it_resolves,
            "Imprint \u{2014} Whenever a player casts an instant or sorcery spell from their hand, exile it instead of putting it into a graveyard as it resolves.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            cast_one_at_random,
            "At the beginning of your upkeep, if there are four or more cards exiled with this artifact, choose one of them at random. You may cast it without paying its mana cost.",
        )
        .condition(four_or_more_exiled),
    ],
    granted_replacements: &[replacements::EXILED_WITH_THIS_AS_IT_RESOLVES],
    ..oracle::RIVER_SONGS_DIARY
};
