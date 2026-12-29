use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a multicolored spell, draw a card" (CR 603.1): the trigger is on a spell's cast, as Mage Tower Referee's
/// is, and its controller draws as it resolves. "{T}: Add one mana of any color" (CR 605.1a) is a mana ability: it adds at once
/// and never uses the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::MULTICOLORED_SPELL_YOU_CAST, effects::draw_a_card, "Whenever you cast a multicolored spell, draw a card."),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::TOME_OF_THE_GUILDPACT
};
