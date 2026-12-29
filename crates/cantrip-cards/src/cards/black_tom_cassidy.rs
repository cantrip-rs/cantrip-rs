use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Add {G}. If you control another Mutant, you gain 1 life." (CR 605.1a, 608.2c): after {G} is added, this creature's
/// controller gains 1 life when another Mutant is a permanent they control. "Another" leaves this creature out of the count,
/// and the type is read through the words of this card's text, as Hero in Training reads its own type.
fn add_green_and_gain_1_life_if_another_mutant(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::G, 1);
    let mutant = g.words(asker.source).subtype(Subtype::Mutant);
    let another = g.permanents_of(asker.controller).into_iter().any(|id| id != asker.source && g.chars(id).has_subtype(mutant));
    if another {
        g.gain_life(asker.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G).by(add_green_and_gain_1_life_if_another_mutant), "{T}: Add {G}. If you control another Mutant, you gain 1 life.")],
    ..oracle::BLACK_TOM_CASSIDY
};
