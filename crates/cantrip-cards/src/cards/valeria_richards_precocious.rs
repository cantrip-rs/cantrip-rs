use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, history, triggers};
use cantrip_oracle as oracle;

/// "Noncreature spells you cast cost {1} less to cast." (CR 601.2f, 118.7a)
fn noncreature_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::noncreature_spells_you_cast(q, source, player, costed, 1)
}

/// "Whenever you cast your first noncreature spell each turn" (CR 603.2, 601.2i): no other noncreature spell was cast by its
/// controller this turn, one cast before Valeria came to the battlefield included.
fn you_cast_your_first_noncreature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = *event else { return None };
    triggers::noncreature_spell_you_cast(q, me, event).filter(|_| history::first_noncreature_spell_this_turn(q, spell, player))
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[noncreature_spells_cost_less],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_your_first_noncreature_spell),
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast your first noncreature spell each turn, draw a card.",
    )],
    ..oracle::VALERIA_RICHARDS_PRECOCIOUS
};
