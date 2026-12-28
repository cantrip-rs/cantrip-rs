use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Electrolyze deals 2 damage divided as you choose among one or two targets. Draw a card." (CR 601.2d, 608.2b, 121.1): the
/// shares are fixed as it is cast and an illegal target's share is lost; with every target illegal the spell doesn't resolve,
/// so no card is drawn.
fn electrolyze(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_divided_among_targets(g, item)?;
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(1, 2)], electrolyze),
    divide: Some(Divide { total: 2, reads: None }),
    ..oracle::ELECTROLYZE
};
