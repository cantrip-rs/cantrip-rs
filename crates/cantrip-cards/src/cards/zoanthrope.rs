use cantrip_api::*;
use cantrip_mechanics::ravenous;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{ward, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Warp Blast \u{2014} When this creature enters, it deals X damage to any target." X is the creature's own X (CR 107.3m),
/// read as the ability resolves; it is not the ability's X, which is 0.
fn warp_blast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    cantrip_mechanics::damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(ravenous::enters),
    abilities: &[
        ravenous::draw_trigger("When Zoanthrope enters, if X is 5 or more, draw a card."),
        ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(THIS_ENTERS, warp_blast, "Warp Blast \u{2014} When this creature enters, it deals X damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::ZOANTHROPE
};
