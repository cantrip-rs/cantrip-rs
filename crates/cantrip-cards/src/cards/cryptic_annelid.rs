use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When this creature enters, scry 1, then scry 2, then scry 3" (CR 701.22a): three scries, each done in full before the next, so
/// the second looks at the cards the first left on top.
fn scry_one_then_two_then_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 1)?;
    g.end_sentence();
    effects::scry(g, item, 2)?;
    g.end_sentence();
    effects::scry(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        cantrip_mechanics::triggers::THIS_ENTERS,
        scry_one_then_two_then_three,
        "When this creature enters, scry 1, then scry 2, then scry 3. (To scry X, look at the top X cards of your library, then put any number of them on the bottom and the rest on top in any order.)",
    )],
    ..oracle::CRYPTIC_ANNELID
};
