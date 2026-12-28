use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{annihilator, an_opponent_sacrifices_a_nontoken_permanent};
use cantrip_oracle as oracle;

/// "Put that card onto the battlefield under your control" (CR 110.2a, 400.7): the card the sacrificed permanent became, in whichever
/// public zone it was put into, and nothing if it has left that zone since.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_opponent_sacrifices_a_nontoken_permanent),
            effects::return_the_subject_under_your_control,
            "Whenever an opponent sacrifices a nontoken permanent, put that card onto the battlefield under your control.",
        ),
        annihilator::<2>("Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)"),
    ],
    ..oracle::IT_THAT_BETRAYS
};
