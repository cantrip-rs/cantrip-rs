use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "If an opponent cast a red instant or sorcery spell this turn" (CR 118.9): the spell as it became cast, wherever it is now.
fn an_opponent_cast_a_red_instant_or_sorcery(q: &dyn Query, asker: &Asker) -> bool {
    let red = q.words(asker.source).color(Color::Red);
    q.state().opponents_ever(asker.controller).any(|opponent| {
        q.history()
            .casts_by(opponent)
            .any(|cast| (cast.is(CardType::Instant) || cast.is(CardType::Sorcery)) && cast.chars(q).colors.has(red))
    })
}

/// "Prevent the next 3 damage that a source of your choice would deal to you and/or permanents you control this turn" (CR 615.7,
/// 609.7a): the source is chosen as this resolves and is no target; the shield of 3 is one, used up across every event that source
/// deals damage in until the turn ends.
fn shield_from_chosen_source(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(source) = prevention::choose_source(g, item, prevention::SOURCE)? else { return Ok(()) };
    let kind = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::Next(3) };
    g.add_effect(item.object, source, kind, Duration::EndOfTurn);
    Ok(())
}

/// Damage the chosen source would deal to the Trap's controller or to a permanent that player controls as it would be dealt.
fn to_you_or_your_permanents(q: &dyn Query, asker: &Asker, chosen: ObjectId, d: &DamageEvent) -> bool {
    prevention::by_chosen_source(q, chosen, d)
        && match d.target {
            Target::Player(player) => player == asker.controller,
            Target::Object(id) => q.controller(id) == asker.controller,
            Target::None | Target::Ability(_) => false,
        }
}

/// "If damage is prevented this way, Refraction Trap deals that much damage to any target" (CR 615.5): to the target the spell had
/// as it resolved, a target changed on the way included. Its legality is not checked again, but damage can be dealt only to a
/// player still in the game or to what is still a creature, planeswalker or battle (CR 120.1).
fn refract(g: &mut dyn Game, asker: &Asker, _chosen: ObjectId, prevented: &[Prevented]) -> Vec<Together> {
    let Some(target) = g.state().left_stack(asker.source).map(|trap| g.state().target(trap, 0)) else { return Vec::new() };
    if !(targets::ANY.filter)(&*g, asker, target) {
        return Vec::new();
    }
    vec![Together::Damage { source: asker.source, to: target, amount: Prevented::total(prevented) }]
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], shield_from_chosen_source),
    ways: &[way(cost("{W}"), ZoneKind::Hand, "Pay {W}").condition(an_opponent_cast_a_red_instant_or_sorcery)],
    granted_preventions: &[GrantedPreventionDef {
        applies: to_you_or_your_permanents,
        then: Some(PreventionThen::IfPrevented(refract)),
        text: "Prevent the next 3 damage that a source of your choice would deal to you and/or permanents you control this turn. If damage is prevented this way, Refraction Trap deals that much damage to any target.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::REFRACTION_TRAP
};
