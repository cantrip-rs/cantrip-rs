use cantrip_api::*;
use cantrip_mechanics::morph;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}"), regenerate::this_effect, "{2}: Regenerate this creature."),
    ],
    ways: &[
        morph::way(Cost::mana(mana("{G}")), "Morph {G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)"),
    ],
    ..oracle::KIN_TREE_WARDEN
};
