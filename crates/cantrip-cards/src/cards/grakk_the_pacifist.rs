use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever you cast an Aura spell that targets a creature an opponent controls" (CR 303.4, 601.2c, 603.2): the targets and
/// their controller are those as the spell is cast (CR 603.2).
fn you_cast_an_aura_at_an_opponents_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if *player != me.controller || !q.chars(*spell).has_subtype(Subtype::Aura) {
        return None;
    }
    let item = q.state().stack.iter().find(|i| i.kind == StackKind::Spell && i.object == *spell)?;
    let at_theirs = q
        .state()
        .targets(item)
        .iter()
        .filter_map(|t| t.object())
        .any(|id| targets::permanent(q, id) && q.controller(id) != me.controller && q.chars(id).is(CardType::Creature));
    if at_theirs { Fired::PLAIN } else { None }
}

/// "Draw a card." This ability triggers only once each turn.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantAttack, Keyword::CantBlock]),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_aura_at_an_opponents_creature),
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast an Aura spell that targets a creature an opponent controls, draw a card. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::GRAKK_THE_PACIFIST
};
