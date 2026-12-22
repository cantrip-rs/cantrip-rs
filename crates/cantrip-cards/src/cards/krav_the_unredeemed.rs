use cantrip_api::*;
use cantrip_mechanics::{partner_with, targets};
use cantrip_oracle as oracle;

/// "Target player draws X cards and gains X life. Put X +1/+1 counters on Krav" (CR 107.3a, 602.2b): X is the number of creatures
/// sacrificed. Krav may be one of them, and is then no longer there to get the counters (CR 400.7).
fn draw_gain_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x as u32;
    if let Some(player) = targets::player(g, item, 0) {
        g.draw(player, x);
        g.gain_life(player, x as i32);
    }
    g.add_counters(item.object, CounterKind::PlusOne, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Regna, the Redeemer",
            "Partner with Regna, the Redeemer (When this creature enters, target player may put Regna into their hand from their library, then shuffle.)"
        ),
        ability(
            cost("{B}").and(measured(&pay::chosen::SACRIFICE, targets::filters::creature)),
            draw_gain_and_grow,
            "{B}, Sacrifice X creatures: Target player draws X cards and gains X life. Put X +1/+1 counters on Krav.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::KRAV_THE_UNREDEEMED
};
