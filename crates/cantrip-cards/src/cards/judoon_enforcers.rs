use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

/// "No more than one creature can attack you each combat." (CR 508.1c). Asked of the attacked player: the cap of one applies
/// only when that player is the Enforcers' controller ("you"), and to no other player or planeswalker. The core reads the
/// rule only while Judoon Enforcers is on the battlefield with its abilities.
fn one_attacker_attacks_you(q: &dyn Query, asker: &Asker, target: Target) -> Option<u32> {
    let Target::Player(player) = target else { return None };
    (player == q.controller(asker.source)).then_some(1)
}

pub static CARD: CardDef = CardDef {
    attack_limits: &[one_attacker_attacks_you],
    abilities: &[suspend::ability(mana("{1}{R}{W}"), "Suspend 6\u{2014}{1}{R}{W}")],
    suspend: Some(SuspendDef { count: 6, cost: mana("{1}{R}{W}") }),
    ..oracle::JUDOON_ENFORCERS
};
