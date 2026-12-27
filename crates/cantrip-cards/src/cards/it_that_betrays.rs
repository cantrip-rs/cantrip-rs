use cantrip_api::*;
use cantrip_mechanics::effects::return_what_it_became_under;
use cantrip_mechanics::triggers::{annihilator, an_opponent_sacrifices_a_nontoken_permanent};
use cantrip_oracle as oracle;

/// "Put that card onto the battlefield under your control" (CR 110.2a, 400.7): the card the sacrificed permanent became, in whichever
/// public zone it was put into, and nothing if it has left that zone since.
fn put_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = item.subject.object() else { return Ok(()) };
    return_what_it_became_under(g, permanent, item.controller, &[])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_opponent_sacrifices_a_nontoken_permanent),
            put_that_card,
            "Whenever an opponent sacrifices a nontoken permanent, put that card onto the battlefield under your control.",
        ),
        annihilator::<2>("Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)"),
    ],
    ..oracle::IT_THAT_BETRAYS
};
