use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "{2}, {T}: Add {B} for each black creature card in your graveyard" (CR 605.1a, 106.4): the colour is read through this
/// land's words, not a bare constant.
fn add_for_each_black_creature_in_graveyard(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let black = g.words(asker.source).color(Color::Black);
    let count = g
        .state()
        .zone(Zone::graveyard(asker.controller))
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).colors.has(black))
        .count();
    g.add_mana(asker.controller, Mana::B, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        mana_ability(cost("{2}, {T}"), add_by(add_for_each_black_creature_in_graveyard), "{2}, {T}: Add {B} for each black creature card in your graveyard."),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::CRYPT_OF_AGADEEM
};
