use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all creatures except for Mageta. Those creatures can't be regenerated." (CR 701.8a, 701.19c): each creature on the
/// battlefield but this one, its controller's others included, destroyed at once.
fn destroy_all_but_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut others = effects::creatures_on_the_battlefield(g);
    others.retain(|&id| id != item.object);
    g.destroy_all_no_regen(&others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}{W}").and(TAP).and(discard_cards(2)),
        destroy_all_but_this,
        "{2}{W}{W}, {T}, Discard two cards: Destroy all creatures except for Mageta. Those creatures can't be regenerated.",
    )],
    ..oracle::MAGETA_THE_LION
};
