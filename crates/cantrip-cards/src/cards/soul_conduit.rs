use cantrip_api::*;
use cantrip_mechanics::{exchange, targets};
use cantrip_oracle as oracle;

/// "Two target players exchange life totals" (CR 701.12c): both, or nothing happens if either is no longer a legal target
/// (CR 608.2b, 701.12a).
fn exchange_life_totals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let [a, b] = targets::legal_players(g, item)[..] {
        exchange::life_totals(g, a, b);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{6}").and(TAP), exchange_life_totals, "{6}, {T}: Two target players exchange life totals.")
        .targets(&[targets::PLAYER.between(2, 2)])],
    ..oracle::SOUL_CONDUIT
};
