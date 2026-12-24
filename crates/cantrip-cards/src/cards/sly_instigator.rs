use cantrip_api::*;
use cantrip_mechanics::{goad, targets};
use cantrip_oracle as oracle;

/// "Until your next turn, target creature an opponent controls can't be blocked. Goad that creature." (CR 509.1b, 611.2a,
/// 701.15a): both last until the ability's controller's next turn, so one instruction gives both.
fn cant_be_blocked_and_goad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        instruction(g, |g| {
            g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::UntilNextTurnOf(item.controller));
            goad::goad(g, item, creature);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}").and(TAP), cant_be_blocked_and_goad, "{U}, {T}: Until your next turn, target creature an opponent controls can't be blocked. Goad that creature.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::SLY_INSTIGATOR
};
