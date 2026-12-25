use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::YOU_PLAY_A_CARD, effects::sacrifice_self, "When you play a card, sacrifice this artifact."),
        ability(cost("{2}"), effects::gain_one_life, "{2}: You gain 1 life."),
    ],
    ..oracle::JUJU_BUBBLE
};
