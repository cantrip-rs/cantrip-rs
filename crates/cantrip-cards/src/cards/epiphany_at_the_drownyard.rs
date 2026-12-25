use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "Reveal the top X plus one cards of your library and separate them into two piles. An opponent chooses one of those piles. Put that
/// pile into your hand and the other into your graveyard." (CR 701.20a, 700.3, 608.2c-d): X may be 0, when one card is separated
/// from an empty pile, either of which the opponent may choose (the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    choose::reveal_top_count_two_piles_one_to_hand_other_to_graveyard(g, item, item.x as usize + 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::EPIPHANY_AT_THE_DROWNYARD };
