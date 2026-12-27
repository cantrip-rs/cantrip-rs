use cantrip_api::*;
use cantrip_mechanics::{triggers, cumulative_upkeep, effects};
use cantrip_mechanics::cumulative_upkeep::Payment;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(Payment::Mana(mana("{2}")), "Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"),
        triggered(
            triggers::THIS_ENTERS,
            |g, item| effects::gain_life(g, item, 20),
            "When this enchantment enters, you gain 20 life.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            effects::you_lose_life::<20>,
            "When this enchantment leaves the battlefield, you lose 20 life.",
        ),
    ],
    ..oracle::ILLUSIONS_OF_GRANDEUR
};
