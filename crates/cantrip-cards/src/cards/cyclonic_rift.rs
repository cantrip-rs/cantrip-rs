use cantrip_api::*;
use cantrip_mechanics::{overload, targets};
use cantrip_oracle as oracle;

/// "Return target nonland permanent you don't control to its owner's hand." Overloaded (CR 702.96a-b), it has no target and
/// returns each nonland permanent its caster doesn't control (CR 109.5), together, each to its owner's hand (CR 400.3) -
/// hexproof and protection don't stop it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents =
        overload::affected(g, item, |chars, controller| !chars.is(CardType::Land) && controller != item.controller);
    g.return_to_hand(&permanents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT_YOU_DONT_CONTROL], effect),
    overload: Some(mana("{6}{U}")),
    ..oracle::CYCLONIC_RIFT
};
