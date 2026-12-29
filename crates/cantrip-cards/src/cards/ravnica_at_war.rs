use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Exile all multicolored permanents." (CR 105.2b, 406.2): every permanent with two or more colors, whoever controls it, in one
/// move; color, not mana cost, so a land is colorless unless something has colored it.
fn exile_multicolored(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let multicolored: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).colors.0.count_ones() >= 2).collect();
    g.exile_all(&multicolored);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exile_multicolored), ..oracle::RAVNICA_AT_WAR };
