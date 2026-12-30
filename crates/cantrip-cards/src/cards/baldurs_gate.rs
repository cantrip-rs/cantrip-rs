use cantrip_api::*;
use cantrip_oracle as oracle;

/// "X is the number of other Gates you control" (CR 106.5, 608.2h): counted as the ability resolves, this land left out. With no
/// other Gate there is no mana to add: `add_mana` of zero adds nothing.
fn add_x_mana_of_one_color(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let gate = g.words(asker.source).subtype(Subtype::Gate);
    let others = g.permanents_of(asker.controller).into_iter().filter(|&id| id != asker.source && g.chars(id).has_subtype(gate)).count();
    if let Some(color) = color {
        g.add_mana(asker.controller, color.mana(), others as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{2}").and(TAP), add_by(add_x_mana_of_one_color).choose_color(), "{2}, {T}: Add X mana of any one color, where X is the number of other Gates you control."),
    ],
    ..oracle::BALDURS_GATE
};
