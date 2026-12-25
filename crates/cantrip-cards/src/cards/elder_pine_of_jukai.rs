use cantrip_api::*;
use cantrip_mechanics::{library, soulshift, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top three cards of your library. Put all land cards revealed this way into your hand and the rest on the bottom of
/// your library in any order." (CR 701.20a, 401.4)
fn reveal_three_lands_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_top_all_to_hand_rest_to_bottom_in_any_order(g, item, 3, &|chars| chars.is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
            reveal_three_lands_to_hand,
            "Whenever you cast a Spirit or Arcane spell, reveal the top three cards of your library. Put all land cards revealed this way into your hand and the rest on the bottom of your library in any order.",
        ),
        soulshift::trigger::<2>("Soulshift 2"),
    ],
    ..oracle::ELDER_PINE_OF_JUKAI
};
