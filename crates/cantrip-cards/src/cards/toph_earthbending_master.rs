use cantrip_api::*;
use cantrip_mechanics::triggers::{LANDFALL, YOU_ATTACK};
use cantrip_mechanics::{earthbend, effects};
use cantrip_oracle as oracle;

/// "Earthbend X, where X is the number of experience counters you have" (CR 701.66a, 107.3, 122.1): read from the ability's
/// controller as the ability resolves (CR 608.2h), not as it triggers. The counters are the player's, so it does not matter which
/// source gave them or whether Toph is still on the battlefield.
fn earthbend_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.state().player(item.controller).experience() as i32;
    earthbend::earthbend(g, item, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            LANDFALL,
            effects::get_an_experience_counter,
            "Landfall \u{2014} Whenever a land you control enters, you get an experience counter.",
        ),
        triggered(
            YOU_ATTACK,
            earthbend_x,
            "Whenever you attack, earthbend X, where X is the number of experience counters you have. (Target land you control becomes a 0/0 creature with haste that's still a land. Put X +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)",
        )
        .targets(&[earthbend::TARGET]),
    ],
    delayed: &[earthbend::RETURN],
    ..oracle::TOPH_EARTHBENDING_MASTER
};
