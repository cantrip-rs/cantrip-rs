use cantrip_api::*;
use cantrip_mechanics::{effects, your_turn};
use cantrip_oracle as oracle;

/// "Target commander you own from the battlefield" (CR 903.3, 115.1): a commander this ability's controller owns, on the battlefield
/// whoever controls it (CR 400.7: a commander in the command zone or a hand is not on the battlefield).
fn commander_you_own_on_the_battlefield(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).commander && q.obj(id).owner == asker.controller && q.state().battlefield().contains(&id))
}

const COMMANDER_YOU_OWN_ON_THE_BATTLEFIELD: TargetSpec = target(commander_you_own_on_the_battlefield);

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_n(Mana::C, 1), "{T}: Add {C}."),
        ability(cost("{2}").and(TAP), effects::return_first_target_to_hand, "{2}, {T}: Return target commander you own from the battlefield to your hand. Activate only during your turn.")
            .targets(&[COMMANDER_YOU_OWN_ON_THE_BATTLEFIELD])
            .condition(your_turn),
    ],
    ..oracle::SANCTUM_OF_ETERNITY
};
