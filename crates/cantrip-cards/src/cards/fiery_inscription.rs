use cantrip_api::*;
use cantrip_mechanics::{effects, the_ring, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, the_ring::the_ring_tempts_you, "When this enchantment enters, the Ring tempts you."),
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            effects::damage_each_opponent_n::<2>,
            "Whenever you cast an instant or sorcery spell, this enchantment deals 2 damage to each opponent.",
        ),
    ],
    ..oracle::FIERY_INSCRIPTION
};
