use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Aura spells you cast cost {1} less to cast." (CR 601.2f, 118.7a). Heroic: "Whenever you cast a spell that targets this creature, put
/// a +1/+1 counter on this creature." (CR 603.2, 601.2c).
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Aura) }>],
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::plus_one_counter_on_this,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature.",
    )],
    ..oracle::HERO_OF_IROAS
};
