use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "{T}: Add {C} for each card you've drawn this turn." (CR 605.1a, 106.1b): read as the mana is added, from the cards its
/// controller has drawn this turn (CR 121.1); none if they have drawn none.
fn add_colorless_for_each_card_drawn_this_turn(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let drawn = history::drawn_this_turn(g, asker.controller);
    g.add_mana(asker.controller, Mana::C, drawn as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::C).by(add_colorless_for_each_card_drawn_this_turn), "{T}: Add {C} for each card you've drawn this turn.")],
    ..oracle::KYDELE_CHOSEN_OF_KRUPHIX
};
