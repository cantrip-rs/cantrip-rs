use cantrip_api::*;
use cantrip_mechanics::{effects, support, targets};
use cantrip_oracle as oracle;

/// "Support 2" (CR 701.41a): a +1/+1 counter on each of up to two target creatures still legal as it resolves, then "Draw a card"
/// (CR 121.1): two instructions in order, the draw happening whatever the support did.
fn support_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    support::support(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], support_and_draw),
    ..oracle::SHOULDER_TO_SHOULDER
};
