use cantrip_api::*;
use cantrip_mechanics::devotion::devotion;
use cantrip_oracle as oracle;

/// "{T}: Add an amount of {G} equal to your devotion to green" (CR 700.5, 605.3b): the devotion counted as the ability
/// resolves. A changed color word changes what is counted, not the mana: {G} is a symbol, not a word (CR 612.2).
fn add_green_equal_to_devotion(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let amount = devotion(g, asker.controller, g.words(asker.source).color(Color::Green));
    g.add_mana(asker.controller, Mana::G, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_by(add_green_equal_to_devotion), "{T}: Add an amount of {G} equal to your devotion to green.")],
    ..oracle::KARAMETRAS_ACOLYTE
};
