use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "If you have seven or more land cards in your hand, flip Sasaya" (CR 608.2c, 710.4): counted as the ability resolves, whatever
/// the hand revealed for its cost held.
fn flip_with_seven_land_cards_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = g.hand_of(item.controller).iter().filter(|&&card| g.chars(card).is(CardType::Land)).count();
    if lands >= 7 {
        effects::flip_self(g, item)?;
    }
    Ok(())
}

/// Sasaya's Essence, the flipped half (CR 710.1b): a legendary enchantment.
pub static FLIPPED: CardDef = CardDef {
    // A triggered mana ability (CR 605.1b).
    abilities: &[triggered(
        when_asked(EventMask::TAPPED, mana::a_land_you_control_is_tapped_for_mana),
        mana::add_a_mana_that_land_produced_per_other_of_its_name,
        "Whenever a land you control is tapped for mana, add an additional one mana of any type that land produced for each other land you control with the same name as it.",
    )
    .mana_ability(mana::A_MANA_PER_OTHER_OF_ITS_NAME)],
    ..oracle::SASAYAS_ESSENCE
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        REVEAL_HAND,
        flip_with_seven_land_cards_in_hand,
        "Reveal your hand: If you have seven or more land cards in your hand, flip Sasaya.",
    )],
    flip: Some(&FLIPPED),
    ..oracle::SASAYA_OROCHI_ASCENDANT
};
