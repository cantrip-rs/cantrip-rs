use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target nonland permanent. Its controller incubates X, where X is its mana value" (CR 608.2b, 608.2h, 400.7, 701.53a):
/// the permanent's controller and mana value are read while it is still on the battlefield, before the exile makes it a new
/// object in exile, so they are the last-known information the rest of the text uses (CR 113.7a). Its controller gets the
/// Incubator, whoever cast the spell; if the target is no longer legal, nothing happens (CR 608.2b).
fn exile_then_its_controller_incubates(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    let x = g.mana_value(permanent) as i32;
    g.exile(permanent);
    tokens::incubate(g, controller, x)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], exile_then_its_controller_incubates),
    ..oracle::EXCISE_THE_IMPERFECT
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
