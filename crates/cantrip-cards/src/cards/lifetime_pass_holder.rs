use cantrip_api::*;
use cantrip_mechanics::{attractions, effects, mana, triggers};
use cantrip_oracle as oracle;

/// "Whenever you roll to visit your Attractions, if you roll a 6" (CR 701.52a): its controller rolled to visit their Attractions
/// and the result is 6. Only this card reads the roll, so the matcher is local.
fn you_roll_to_visit_a_six(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::RolledToVisit { player, result } if *player == me.controller && *result == 6 => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    // "This creature enters tapped." (CR 614.1d): the shared tapped entry.
    enters: Some(mana::enters_tapped),
    abilities: &[
        // "When this creature dies, open an Attraction." (CR 700.4): its controller at its death opens one.
        triggered(triggers::THIS_DIES, attractions::open_an_attraction, "When this creature dies, open an Attraction."),
        // It returns this card from the graveyard, so it functions only there (CR 113.6k).
        triggered(
            when_asked(EventMask::ROLLED_TO_VISIT, you_roll_to_visit_a_six).functions_in(IN_A_GRAVEYARD),
            effects::may_return_this_card_to_battlefield,
            "Whenever you roll to visit your Attractions, if you roll a 6, you may return this card from your graveyard to the battlefield.",
        ),
    ],
    ..oracle::LIFETIME_PASS_HOLDER
};
