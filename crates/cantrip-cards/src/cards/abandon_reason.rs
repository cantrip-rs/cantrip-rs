use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +1/+0 and gain first strike until end of turn." (CR 611.2a, 702.7). The same body as
/// Seize Opportunity's mode, with +1/+0 and first strike.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], abandon_reason),
    madness: Some(mana("{1}{R}")),
    ..oracle::ABANDON_REASON
};

fn abandon_reason(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain(g, item, 1, 0, Keyword::FirstStrike)
}
