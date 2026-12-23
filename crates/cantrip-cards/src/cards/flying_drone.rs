use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This ability costs {1}{U} less to activate if another creature with flying entered the battlefield under your control this turn"
/// (CR 601.2f, 602.2b, 603.6a): a permanent that was a creature with flying as it entered under the activating player's control,
/// whatever it is and wherever it has gone since.
fn less_after_another_flying_creature_entered(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let entered = q.history().entered().any(|e| {
        e.permanent != asker.source && e.controller == asker.controller && e.is(CardType::Creature) && e.chars(q).keywords.has(Keyword::Flying)
    });
    if entered { CostDelta::less_mana(mana("{1}{U}")) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}").and(TAP),
        effects::loot,
        "{1}{U}, {T}: Draw a card, then discard a card. This ability costs {1}{U} less to activate if another creature with flying entered the battlefield under your control this turn.",
    )
    .cost_change(less_after_another_flying_creature_entered)],
    ..oracle::FLYING_DRONE
};
