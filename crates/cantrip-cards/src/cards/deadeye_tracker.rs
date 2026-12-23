use cantrip_api::*;
use cantrip_mechanics::{effects, explore, targets};
use cantrip_oracle as oracle;

/// "Exile two target cards from an opponent's graveyard. This creature explores." The targets still legal are exiled together, and the
/// explore follows even if this creature has left the battlefield (CR 608.2b, 701.44c).
fn exile_two_then_explore(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_targets(g, item)?;
    explore(g, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(TAP),
        exile_two_then_explore,
        "{1}{B}, {T}: Exile two target cards from an opponent's graveyard. This creature explores.",
    )
    .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD, targets::ANOTHER_CARD_IN_THE_SAME_GRAVEYARD])],
    ..oracle::DEADEYE_TRACKER
};
