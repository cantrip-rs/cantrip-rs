use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Wind Walk — {8}: Up to two target creatures each get +2/+2 and gain flying until end of turn." (CR 611.2a, 702.9)
fn up_to_two_get_and_gain_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain(g, item, 2, 2, Keyword::Flying)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{8}"),
        up_to_two_get_and_gain_flying,
        "Wind Walk \u{2014} {8}: Up to two target creatures each get +2/+2 and gain flying until end of turn.",
    )
    .targets(&[targets::CREATURE.between(0, 2)])],
    ..oracle::BANES_INVOKER
};
