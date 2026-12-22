use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// The Adventure (CR 716): Dread Whispers, "You draw a card and you lose 1 life."
pub static DREAD_WHISPERS: CardDef = CardDef { spell: spell(&[], effects::draw_a_card_and_lose_1_life), ..oracle::DREAD_WHISPERS };

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::may_cast_this_from_your_graveyard_as_an_adventure,
        "When this creature dies, you may cast it from your graveyard as an Adventure until the end of your next turn.",
    )],
    adventure: Some(&DREAD_WHISPERS),
    ..oracle::MOSSWOOD_DREADKNIGHT
};

pub static EXTRA: &[&CardDef] = &[&DREAD_WHISPERS];
