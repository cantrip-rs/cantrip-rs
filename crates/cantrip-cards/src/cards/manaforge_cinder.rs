use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}: Add {B} or {R}. Activate no more than three times each turn." A mana ability (CR 605.1a): no target, and it adds mana when it
    // resolves; the controller chooses the colour, one of the two named, as it resolves. The limit is CR 602.5b.
    abilities: &[mana_ability(cost("{1}"), add_one_of(&[Color::Black, Color::Red]), "{1}: Add {B} or {R}. Activate no more than three times each turn.").times_each_turn(3)],
    ..oracle::MANAFORGE_CINDER
};
