use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, put three +1/+1 counters on this creature." (CR 603.2, 601.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::three_plus_one_counters_on_this,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, put three +1/+1 counters on this creature.",
    )],
    ..oracle::CENTAUR_BATTLEMASTER
};
