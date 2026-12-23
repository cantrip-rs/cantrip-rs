use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{library, tokens};
use cantrip_oracle as oracle;

/// "Sacrifice a Treasure: Exile the top card of your library. You may play it this turn." (CR 118.3, 601.3, 305.1): the sacrifice is
/// the cost, so an unpayable one leaves the library alone, and the card is playable only until the turn ends.
pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this enchantment enters, create three Treasure tokens" (CR 111.10a): under its controller, together.
        triggered(
            THIS_ENTERS,
            |g: &mut dyn Game, item: &StackItem| {
                tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 3, false)?;
                Ok(())
            },
            "When this enchantment enters, create three Treasure tokens. (They're artifacts with \"{T}, Sacrifice this token: Add one mana of any color.\")",
        ),
        ability(
            sacrifice(1, filters::treasure),
            library::exile_top_card_play_this_turn,
            "Sacrifice a Treasure: Exile the top card of your library. You may play it this turn.",
        ),
    ],
    ..oracle::HEROES_FOR_HIRE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
