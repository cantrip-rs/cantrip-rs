use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(triggers::ARTIFACT_SPELL_YOU_CAST, effects::plus_one_counter_on_this, "Whenever you cast an artifact spell, put a +1/+1 counter on this creature."),
    ],
    ..oracle::PATCHWORK_AUTOMATON
};
