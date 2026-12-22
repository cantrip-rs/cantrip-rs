use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The spells are counted as they are cast (CR 601.2i), those cast before this creature was on the battlefield too.
        triggered(triggers::YOU_CAST_YOUR_SECOND_SPELL, effects::gain_life_amount::<2>, "Whenever you cast your second spell each turn, you gain 2 life."),
        foretell::ABILITY,
    ],
    foretell: Some(mana("{W}")),
    ..oracle::DOOMSKAR_ORACLE
};
