use cantrip_api::*;
use cantrip_mechanics::explore;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, it explores." (CR 701.44a, 603.6a). The creature explores even if it has left the battlefield
/// by the time the ability resolves (CR 701.44c: its last known information says who controlled it).
fn explores(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    explore(g, item.object)
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Menace",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, explores, "When this creature enters, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)"),
    ],
    ..oracle::DIRE_FLEET_INTERLOPER
};
