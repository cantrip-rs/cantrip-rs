use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Artifact, instant, and sorcery spells your opponents cast cost {1} more to cast." (CR 601.2f): {1} once for a spell of two of the types.
fn tax(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(id) if player != q.controller(source) => {
            let chars = q.chars(id);
            if chars.is(CardType::Artifact) || chars.is(CardType::Instant) || chars.is(CardType::Sorcery) { CostDelta::more(1) } else { CostDelta::NONE }
        }
        _ => CostDelta::NONE,
    }
}

/// "All damage that would be dealt to and dealt by target permanent".
fn to_or_by_it(_: &dyn Query, _: &Asker, permanent: ObjectId, damage: &DamageEvent) -> bool {
    damage.source == permanent || damage.target == Target::Object(permanent)
}

/// "−1: Until your next turn, prevent all damage that would be dealt to and dealt by target permanent an opponent controls." (CR 615.1):
/// it lasts whether or not Dovin does, and whoever controls the permanent later.
fn neutralize(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = targets::object(g, item, 0) {
        let prevention = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All };
        g.add_effect(item.object, permanent, prevention, Duration::UntilNextTurnOf(item.controller));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[tax],
    abilities: &[ability(
        loyalty(-1),
        neutralize,
        "\u{2212}1: Until your next turn, prevent all damage that would be dealt to and dealt by target permanent an opponent controls.",
    )
    .targets(&[targets::PERMANENT_AN_OPPONENT_CONTROLS])],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all damage dealt to and dealt by it",
        damage: "damage",
        of_it: Some("to and dealt by it"),
        applies: to_or_by_it,
        portion: None,
        then: None,
        gain_prevented: false,
        text: "Until your next turn, prevent all damage that would be dealt to and dealt by target permanent an opponent controls.",
    }],
    ..oracle::DOVIN_HAND_OF_CONTROL
};
