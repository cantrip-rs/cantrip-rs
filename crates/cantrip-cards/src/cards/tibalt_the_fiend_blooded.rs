use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of all creatures until end of turn. Untap them. They gain haste until end of turn." Those on the battlefield as
/// the ability resolves, your own among them (CR 611.2c).
fn take_all_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    effects::gain_control_untap_and_haste_until_end_of_turn(g, item, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::draw_then_discard_at_random::<1, 1>, "+1: Draw a card, then discard a card at random."),
        ability(
            loyalty(-4),
            effects::damage_target_player_for_cards_in_hand,
            "\u{2212}4: Tibalt deals damage equal to the number of cards in target player's hand to that player.",
        )
        .targets(&[targets::PLAYER]),
        ability(
            loyalty(-6),
            take_all_creatures,
            "\u{2212}6: Gain control of all creatures until end of turn. Untap them. They gain haste until end of turn.",
        ),
    ],
    ..oracle::TIBALT_THE_FIEND_BLOODED
};
