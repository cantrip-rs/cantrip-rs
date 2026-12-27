use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, look at the top three cards of your library. You may reveal an
/// enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in any order." (CR 603.2,
/// 701.20a, 401.4). The enchantment chosen is revealed and put into the hand; the rest go to the bottom in an order the player
/// chooses. With no enchantment among the three, nobody is asked for a card, and the order is still the player's to choose.
fn look_for_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, 3, select::ENCHANTMENT_CARD, true, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        look_for_an_enchantment,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, look at the top three cards of your library. You may reveal an enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
    )],
    ..oracle::MELETIS_ASTRONOMER
};
