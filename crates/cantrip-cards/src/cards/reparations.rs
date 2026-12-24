use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a spell that targets you or a creature you control, you may draw a card" (CR 603.2, 601.2c, 121.3): one
/// trigger per spell however many of those it targets (CR 603.2c). A targeting ability does not count, since only a spell is cast.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, an_opponent_casts_a_spell_targeting_you_or_a_creature_you_control),
        effects::may_draw_a_card,
        "Whenever an opponent casts a spell that targets you or a creature you control, you may draw a card.",
    )],
    ..oracle::REPARATIONS
};

fn an_opponent_casts_a_spell_targeting_you_or_a_creature_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if !q.state().opponents(me.controller).any(|o| o == *player) {
        return None;
    }
    let item = q.state().stack.iter().find(|i| i.kind == StackKind::Spell && i.object == *spell)?;
    let hits = q.state().targets(item).iter().any(|t| match t {
        Target::Player(p) => *p == me.controller,
        _ => t.object().is_some_and(|id| q.chars(id).is(CardType::Creature) && q.controller(id) == me.controller),
    });
    if hits { Fired::PLAIN } else { None }
}
