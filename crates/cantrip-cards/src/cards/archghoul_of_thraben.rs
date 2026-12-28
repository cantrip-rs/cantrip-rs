use cantrip_api::*;
use cantrip_mechanics::{lands, library, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealZombieToHand",
    "reveal it and put it into your hand?",
    "Only a Zombie card is. If you don't, you may put it into your graveyard instead",
    "Reveal it",
    "Don't",
);

/// "Look at the top card of your library. If it's a Zombie card, you may reveal it and put it into your hand. If you don't
/// put the card into your hand, you may put it into your graveyard." (CR 701.20a.) "Zombie" is a word of the text (CR 612).
fn look_at_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    library::look_at_top_may_take_else_bin(g, item, &REVEAL, |g, top| g.chars(top).has_subtype(zombie))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Zombie) }>),
        look_at_the_top_card,
        "Whenever this creature or another Zombie you control dies, look at the top card of your library. If it's a Zombie card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it into your graveyard.",
    )],
    ..oracle::ARCHGHOUL_OF_THRABEN
};
