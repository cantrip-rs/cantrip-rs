use cantrip_api::*;
use cantrip_mechanics::{banding, effects, triggers};
use cantrip_oracle as oracle;

/// "Activate only if you control a legendary creature" (CR 602.5): a creature permanent that is legendary (CR 205.4a) under
/// the controller of the ability, read through the layers as it is now; an opponent's does not count.
fn you_control_a_legendary_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| banding::legendary_creature(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature enters, scry 1." (CR 603.1, 701.22a)
        triggered(triggers::THIS_ENTERS, effects::scry_one, "When this creature enters, scry 1."),
        // "Return this card from your graveyard to the battlefield tapped" (CR 400.7, 113.6m): the return works only from the
        // graveyard, where the card is not a creature.
        ability(cost("{2}{B}"), effects::return_this_card_to_battlefield_tapped, "{2}{B}: Return this card from your graveyard to the battlefield tapped. Activate only if you control a legendary creature.")
            .from(ZoneKind::Graveyard)
            .condition(you_control_a_legendary_creature),
    ],
    ..oracle::HAUNT_OF_THE_DEAD_MARSHES
};
