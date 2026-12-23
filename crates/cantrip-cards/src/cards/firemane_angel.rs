use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_mechanics::{effects, your_upkeep};
use cantrip_oracle as oracle;

/// "If Firemane Angel is in your graveyard or on the battlefield" (CR 603.4): asked as the ability triggers and again as it
/// resolves, of the object it triggered from. Once that has changed zones it is a new object (CR 400.7), so an Angel that died
/// or was returned in between gains nothing, as its ruling says.
fn in_your_graveyard_or_on_the_battlefield(q: &dyn Query, asker: &Asker) -> bool {
    let zone = q.obj(asker.source).zone;
    is_live(q, asker.source) && (zone == Zone::graveyard(asker.controller) || zone == Zone::BATTLEFIELD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, if Firemane Angel is in your graveyard or on the battlefield, you may gain 1 life."
        // It functions from both zones (CR 113.6b); in the graveyard its owner is its controller (CR 109.4, 113.8).
        triggered(YOUR_UPKEEP, effects::may_gain_1_life, "At the beginning of your upkeep, if Firemane Angel is in your graveyard or on the battlefield, you may gain 1 life.")
            .condition(in_your_graveyard_or_on_the_battlefield)
            .functions_in(IN_A_GRAVEYARD.union(ON_THE_BATTLEFIELD)),
        // "{6}{R}{R}{W}{W}: Return this card from your graveyard to the battlefield. Activate only during your upkeep."
        ability(
            cost("{6}{R}{R}{W}{W}"),
            effects::return_this_card_to_battlefield,
            "{6}{R}{R}{W}{W}: Return this card from your graveyard to the battlefield. Activate only during your upkeep.",
        )
        .from(ZoneKind::Graveyard)
        .condition(your_upkeep),
    ],
    ..oracle::FIREMANE_ANGEL
};
