use cantrip_api::*;
use cantrip_mechanics::{effects, party};
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each creature in your party" (CR 700.8a, CR 602.2b): the party is counted as the
/// ability is activated, among creatures its controller controls on the battlefield. The Stalker is a Rogue, so it counts itself.
fn less_per_creature_in_your_party(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(party::size(q, asker.controller))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{U}"),
        effects::this_gets_and_cant_be_blocked_this_turn::<1, 0>,
        "{4}{U}: This creature gets +1/+0 until end of turn and can't be blocked this turn. This ability costs {1} less to activate for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)",
    )
    .cost_change(less_per_creature_in_your_party)],
    ..oracle::SEAFLOOR_STALKER
};
