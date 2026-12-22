use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Target attacking creature with flying" (CR 115.1, 506.4, 702.9): an attacking creature, of any player's, that has flying.
fn attacking_creature_with_flying(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.state().attackers.iter().any(|a| a.id == id) && q.chars(id).keywords.has(Keyword::Flying))
}

/// "If a black creature with flying is attacking" (CR 506.4): one of the attackers of every player is a black creature with flying.
fn a_black_flyer_is_attacking(q: &dyn Query, asker: &Asker) -> bool {
    q.state().attackers.iter().any(|a| {
        let chars = q.chars(a.id);
        chars.is(CardType::Creature) && chars.keywords.has(Keyword::Flying) && chars.colors.has(q.words(asker.source).color(Color::Black))
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(attacking_creature_with_flying)], effects::destroy_first_target),
    ways: &[way(cost("{G}"), ZoneKind::Hand, "Pay {G}").condition(a_black_flyer_is_attacking)],
    ..oracle::SLINGBOW_TRAP
};
