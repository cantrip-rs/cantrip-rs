use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell with mana value 3 or less." (CR 115.1, 202.3, 608.2b): the target is a spell on the stack whose mana value is
/// checked as it is cast and again as it resolves. An {X} counts as the value chosen for it on the stack (CR 202.3e), so Walking
/// Ballista cast for X = 1 has value 2 and is a legal target, and cast for X = 2 has value 4 and is not.
pub static MESMERIC_GLARE: CardDef = CardDef {
    spell: spell(&[target(targets::spell_with_mana_value_at_most::<3>)], effects::counter_first_target),
    ..oracle::MESMERIC_GLARE
};

/// Flying (CR 702.9) is a keyword from the content JSON, so this creature has no ability of its own. Its Adventure, Mesmeric Glare, is
/// exiled as it resolves (CR 716.3d), and the 2/1 can then be cast from exile for {U}{U}.
pub static CARD: CardDef = CardDef {
    adventure: Some(&MESMERIC_GLARE),
    ..oracle::HYPNOTIC_SPRITE
};

pub static EXTRA: &[&CardDef] = &[&MESMERIC_GLARE];
