use cantrip_api::*;
use cantrip_mechanics::raid;
use cantrip_oracle as oracle;

/// "Add {R}{W}{B}" (CR 106.4): one mana of each of the three colors, by a triggered ability that uses the stack, as it is no mana
/// ability (CR 605.1b; the 2014-09-20 ruling).
fn add_r_w_b(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 1);
    g.add_mana(item.controller, Mana::W, 1);
    g.add_mana(item.controller, Mana::B, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[raid::enters(add_r_w_b, "Raid \u{2014} When this creature enters, if you attacked this turn, add {R}{W}{B}.").produces_mana()],
    ..oracle::MARDU_WARSHRIEKER
};
