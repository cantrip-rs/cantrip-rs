use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts an instant or sorcery spell" (CR 603.2, 601.2i): any player's spell, this ability's controller's
/// included, read as it stands on the stack; a copy is not cast (CR 707.10), so it makes no `SpellCast` event.
fn a_player_casts_an_instant_or_sorcery_spell(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    triggers::player_casts_spell_of_type(q, event, CardType::Instant).or_else(|| triggers::player_casts_spell_of_type(q, event, CardType::Sorcery))
}

/// "This spell can't be countered" (CR 101.2, 701.6a) and flying (CR 702.9) are core keywords from the content file.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_A_CARD,
            effects::damage_first_target::<1>,
            "Whenever you draw a card, Niv-Mizzet deals 1 damage to any target.",
        )
        .targets(&[targets::ANY]),
        triggered(
            when_asked(EventMask::SPELL_CAST, a_player_casts_an_instant_or_sorcery_spell),
            |g, item| effects::draw(g, item, 1),
            "Whenever a player casts an instant or sorcery spell, you draw a card.",
        ),
    ],
    ..oracle::NIV_MIZZET_PARUN
};
