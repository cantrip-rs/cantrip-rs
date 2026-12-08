use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_chosen, targets, triggers};
use cantrip_oracle as oracle;

/// "That player sacrifices a creature of their choice" (CR 701.21a): the opponent whose upkeep it is (the trigger's subject,
/// fixed as it triggered) chooses.
fn that_player_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::return_first_target_to_battlefield,
            "At the beginning of your upkeep, return target creature card from your graveyard to the battlefield.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        triggered(triggers::EACH_OPPONENTS_UPKEEP, that_player_sacrifices_a_creature,
            "At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice."),
    ],
    ..oracle::SHEOLDRED_WHISPERING_ONE
};
