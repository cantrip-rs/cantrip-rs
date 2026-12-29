use cantrip_api::*;
use cantrip_mechanics::{devotion, prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next X damage that would be dealt to target creature this turn, where X is your devotion to white" (CR 615.7,
/// 700.5): X is counted as the spell resolves, and the shield of X is on the first target, until end of turn. Zero prevents nothing.
fn prevent_next_devotion_to_white(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = devotion::devotion(g, item.controller, g.words(item.object).color(Color::White));
    prevention::this_turn(g, item, Target::Object(creature), 0, Shield::Next(x));
    Ok(())
}

/// "If damage is prevented this way, Acolyte's Reward deals that much damage to any target" (CR 615.5): the spell's second target,
/// as it resolved, is dealt the damage prevented, by Acolyte's Reward itself (not the damage's source). It is dealt nothing if that
/// target is no longer legal (CR 608.2b): the prevention still happened.
fn deal_prevented_to_any_target(g: &mut dyn Game, asker: &Asker, _affected: ObjectId, prevented: &[Prevented]) -> Vec<Together> {
    let Some(target) = g.state().left_stack(asker.source).map(|spell| g.state().target(spell, 1)) else { return Vec::new() };
    if !(targets::ANY.filter)(&*g, asker, target) {
        return Vec::new();
    }
    vec![Together::Damage { source: asker.source, to: target, amount: Prevented::total(prevented) }]
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::ANY], prevent_next_devotion_to_white),
    granted_preventions: &[GrantedPreventionDef {
        then: Some(PreventionThen::IfPrevented(deal_prevented_to_any_target)),
        text: "Prevent the next X damage that would be dealt to target creature this turn, where X is your devotion to white. If damage is prevented this way, Acolyte's Reward deals that much damage to any target.",
        ..prevention::ANY_DAMAGE
    }],
    ..oracle::ACOLYTES_REWARD
};
