use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_targets, targets};
use cantrip_oracle as oracle;

/// "Exile up to two target creatures you control, then return those cards to the battlefield under their owner's control. Draw a
/// card." With no target chosen the card is still drawn; with every chosen target gone the spell doesn't resolve (CR 608.2b).
fn exile_them_and_return_them_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_and_return_targets(g, item)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL.between(0, 2)], exile_them_and_return_them_then_draw),
    ..oracle::ILLUSIONISTS_STRATAGEM
};
