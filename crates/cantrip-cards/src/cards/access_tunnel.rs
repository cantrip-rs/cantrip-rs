use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Add {C}." is the land's colorless mana ability (CR 605.1a). "{3}, {T}: Target creature with power 3 or less can't be
/// blocked this turn." (CR 509.1b): any creature, its controller's or an opponent's, whose power is judged as it is targeted and
/// again as the ability resolves (CR 608.2b); once the effect has begun it lasts the turn whatever the creature's power becomes
/// (CR 611.2a), as the official ruling says.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}").and(TAP),
            effects::target_creature_cant_be_blocked_this_turn,
            "{3}, {T}: Target creature with power 3 or less can't be blocked this turn.",
        )
        .targets(&[target(targets::creature_with_power_at_most::<3>)]),
    ],
    ..oracle::ACCESS_TUNNEL
};
