use cantrip_api::*;
use cantrip_mechanics::effects::gain_life_amount;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal a creature or enchantment card from among them and put it into
/// your hand. Put the rest on the bottom of your library in a random order. If you didn't put a card into your hand this way,
/// you gain 4 life." (CR 401.4, 701.20, 119.1). The life is gained when nothing was taken, for any reason.
fn look_for_a_creature_or_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let taken = library::look_at_top(
        g,
        item.controller,
        item.object,
        5,
        (0, 1),
        true,
        |c| c.is(CardType::Creature) || c.is(CardType::Enchantment),
        Rest::BottomRandom,
    )?;
    if taken.is_empty() {
        gain_life_amount::<4>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_a_creature_or_enchantment,
        "When this creature enters, look at the top five cards of your library. You may reveal a creature or enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. If you didn't put a card into your hand this way, you gain 4 life.",
    )],
    ..oracle::BLOSSOM_PRANCER
};
