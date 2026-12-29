use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Double the amount of each type of unspent mana you have" (CR 106.1b, 106.4, 605.1a): as much again of each of the six types as
/// its controller's pool holds, restricted mana counted too. The mana added has no restriction and no rider (the rulings).
fn double_your_unspent_mana(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let you = asker.controller;
    let unspent: Vec<(Mana, u32)> = Mana::ALL.into_iter().map(|m| (m, g.state().mana_from_of(you).map(|e| e.pool.get(m)).sum())).collect();
    for (mana, amount) in unspent {
        if amount > 0 {
            g.add_mana(you, mana, amount);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(cost("{3}").and(TAP), add_by(double_your_unspent_mana), "{3}, {T}: Double the amount of each type of unspent mana you have.")],
    ..oracle::DOUBLING_CUBE
};
