use cantrip_api::*;
use cantrip_mechanics::{devour, effects};
use cantrip_oracle as oracle;

/// "{G}: This creature gains trample until end of turn." (CR 611.2a): the ability's effect on this creature, to its end of turn.
fn gain_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_until_end_of_turn(g, item, Keyword::Trample)
}

/// "Devour 2" (CR 702.82a): two +1/+1 counters for each creature it devours.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<2>),
    abilities: &[ability(cost("{G}"), gain_trample, "{G}: This creature gains trample until end of turn.")],
    ..oracle::THORN_THRASH_VIASHINO
};
