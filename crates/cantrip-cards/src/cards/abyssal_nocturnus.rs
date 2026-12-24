use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent discards a card, this creature gets +2/+2 and gains fear until end of turn." (CR 611.2a, 613.4c, 702.36):
/// the pump and the fear are one effect on this creature, and both end at the cleanup step of this turn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_DISCARDS,
        plus_two_and_fear,
        "Whenever an opponent discards a card, this creature gets +2/+2 and gains fear until end of turn.",
    )],
    ..oracle::ABYSSAL_NOCTURNUS
};

fn plus_two_and_fear(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets_and_gains(g, item, 2, 2, Keyword::Fear)
}
