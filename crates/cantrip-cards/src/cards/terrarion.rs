use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "Add two mana in any combination of colors." (CR 106.1b): a color chosen for each as the ability resolves.
fn add_two(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    mana::add_in_any_combination(g, asker, ColorSet(0b11111), 2)
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(cost("{2}, {T}").and(SACRIFICE_THIS), add_by(add_two).yields_any(2), "{2}, {T}, Sacrifice this artifact: Add two mana in any combination of colors."),
        // "When this artifact is put into a graveyard from the battlefield, draw a card." (CR 700.4, 603.10a).
        triggered(THIS_DIES, effects::draw_a_card, "When this artifact is put into a graveyard from the battlefield, draw a card."),
    ],
    ..oracle::TERRARION
};
