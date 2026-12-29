use cantrip_api::*;
use cantrip_mechanics::{devotion, prevention, targets};
use cantrip_oracle as oracle;

/// The two shields of `granted_preventions`.
const DEALS_IT: u8 = 0;
const ONLY_PREVENTS: u8 = 1;

const TEXT: &str = "Prevent the next X damage that would be dealt to target creature this turn, where X is your devotion to white. If damage is prevented this way, Acolyte's Reward deals that much damage to any target.";

/// "Prevent the next X damage that would be dealt to target creature this turn, where X is your devotion to white" (CR 615.7,
/// 700.5): X is counted as the spell resolves, and the shield of X is on the first target, until end of turn. Zero prevents nothing. A second
/// target that is illegal as the spell resolves is dealt nothing later (CR 608.2b, the ruling): the shield is then the one that only prevents.
fn prevent_next_devotion_to_white(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = devotion::devotion(g, item.controller, g.words(item.object).color(Color::White));
    let index = if g.target_legal(item, 1) { DEALS_IT } else { ONLY_PREVENTS };
    prevention::this_turn(g, item, Target::Object(creature), index, Shield::Next(x));
    Ok(())
}

/// "If damage is prevented this way, Acolyte's Reward deals that much damage to any target" (CR 615.5): the spell's second target,
/// as it resolved, is dealt the damage prevented, by Acolyte's Reward itself (not the damage's source). Whether it is still a legal target
/// no longer matters (the ruling), but damage can be dealt only to a player in the game or to what is still a creature, planeswalker or
/// battle (CR 120.1).
fn deal_prevented_to_any_target(g: &mut dyn Game, asker: &Asker, _affected: ObjectId, prevented: &[Prevented]) -> Vec<Together> {
    let Some(target) = g.state().left_stack(asker.source).map(|spell| g.state().target(spell, 1)) else { return Vec::new() };
    if !(targets::ANY.filter)(&*g, asker, target) {
        return Vec::new();
    }
    vec![Together::Damage { source: asker.source, to: target, amount: Prevented::total(prevented) }]
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::ANY], prevent_next_devotion_to_white),
    granted_preventions: &[
        GrantedPreventionDef { then: Some(PreventionThen::IfPrevented(deal_prevented_to_any_target)), text: TEXT, ..prevention::ANY_DAMAGE },
        GrantedPreventionDef { text: TEXT, ..prevention::ANY_DAMAGE },
    ],
    ..oracle::ACOLYTES_REWARD
};
