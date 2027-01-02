use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::{lands, statics, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal a Knight, Aura, Equipment, or legendary artifact card from among
/// them and put it into your hand. Put the rest on the bottom of your library in a random order." (CR 401.4, 701.20a, 205.4a):
/// the three subtypes are words of its text (CR 612.2), and a Knight card need not be a creature card.
fn look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (knight, aura, equipment) = (words.subtype(Subtype::Knight), words.subtype(Subtype::Aura), words.subtype(Subtype::Equipment));
    look_at_top(
        g,
        item.controller,
        item.object,
        5,
        (0, 1),
        true,
        |c| c.has_subtype(knight) || c.has_subtype(aura) || c.has_subtype(equipment) || (c.supertypes.legendary && c.is(CardType::Artifact)),
        Rest::BottomRandom,
    )?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look,
        "When this creature enters, if you control another Knight, look at the top five cards of your library. You may reveal a Knight, Aura, Equipment, or legendary artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )
    // The intervening "if" (CR 603.4).
    .condition(statics::you_control_another::<{ lands::sub(Subtype::Knight) }>)],
    ..oracle::ACCLAIMED_CONTENDER
};
