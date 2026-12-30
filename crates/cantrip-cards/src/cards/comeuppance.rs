use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "All damage that would be dealt to you and planeswalkers you control this turn by sources you don't control" (CR 615.1): judged as
/// each damage would be dealt.
fn to_you_and_your_planeswalkers_by_sources_you_dont_control(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    q.controller(d.source) != asker.controller
        && match d.target {
            Target::Player(player) => player == asker.controller,
            Target::Object(id) => q.controller(id) == asker.controller && q.chars(id).is(CardType::Planeswalker),
            Target::None | Target::Ability(_) => false,
        }
}

/// "If damage from a creature source is prevented this way, Comeuppance deals that much damage to that creature. If damage from a
/// noncreature source is prevented this way, Comeuppance deals that much damage to the source's controller." (CR 615.5): each source's
/// damage by itself, what it would have dealt to all of them together, and dealt by Comeuppance. The source as it last existed, if it has
/// left (CR 608.2h).
fn deal_it_back(g: &mut dyn Game, asker: &Asker, _: ObjectId, prevented: &[Prevented]) -> Vec<Together> {
    let mut sources: Vec<ObjectId> = Vec::new();
    for part in prevented {
        if !sources.contains(&part.source) {
            sources.push(part.source);
        }
    }
    let deal = |source: ObjectId| {
        let to = if g.chars(source).is(CardType::Creature) { Target::Object(source) } else { Target::Player(g.controller(source)) };
        Together::Damage { source: asker.source, to, amount: prevented.iter().filter(|part| part.source == source).map(|part| part.amount).sum() }
    };
    sources.into_iter().map(deal).collect()
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        prevention::this_turn(g, item, Target::None, 0, Shield::All);
        Ok(())
    }),
    granted_preventions: &[GrantedPreventionDef {
        hint: "Prevent damage to you and planeswalkers you control from sources you don't control, and deal it back",
        applies: to_you_and_your_planeswalkers_by_sources_you_dont_control,
        then: Some(PreventionThen::IfPrevented(deal_it_back)),
        ..prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to you and planeswalkers you control this turn by sources you don't control. If damage from a creature source is prevented this way, Comeuppance deals that much damage to that creature. If damage from a noncreature source is prevented this way, Comeuppance deals that much damage to the source's controller.")
    }],
    ..oracle::COMEUPPANCE
};
