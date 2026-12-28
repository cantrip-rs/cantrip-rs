use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a player casts a spell, if no mana was spent to cast it" (CR 603.2, 603.4, 601.2h): any player's, the
/// controller's too. Mana spent on an additional or alternative cost counts (the ruling), a cost reduced to {0} spends none,
/// and a spell copied onto the stack was not cast. What was spent is settled as the spell is cast, so the "if" holds for as
/// long as the ability waits.
fn a_player_casts_a_spell_without_spending_mana(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, .. } if q.obj(spell).spent.total() == 0 => Fired::about(Target::Object(spell)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, a_player_casts_a_spell_without_spending_mana),
            effects::counter_subject_spell,
            "Whenever a player casts a spell, if no mana was spent to cast it, counter that spell.",
        ),
        ability(cost("{1}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{1}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::VEXING_BAUBLE
};
